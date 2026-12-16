//! Draws a MathML tree into raster alpha masks, PNG previews, EMF metafiles, and SVG.
//!
//! Word and WPS show an embedded OLE object through a cached *picture*; without
//! one the object is an empty frame. This module drives a TeX-style box layout
//! engine over embedded STIX Two fonts, following MathType's style conventions:
//!
//! ```text
//! MathNode (&str/XML tree)
//!   └─► layout::layout_math(math, font_pt) -> (LBox, em_px)
//!         ├─► render_preview / rasterize       -> Canvas coverage -> PNG (`png`)
//!         ├─► render_alpha_{fit,at}            -> scaled `AlphaMask` (UI bitmaps)
//!         ├─► render_interactive[_alpha_scaled]-> `InteractivePreview` (`HitRegion` + mask)
//!         ├─► emf::render_emf[_with_mtef]      -> vector EMF (+ optional MTEF record)
//!         └─► svg::render_svg                  -> vector SVG
//! ```
//!
//! * `layout` – box layout, one module per MathType palette group
//! * [`font`]   – font loading and glyph metrics / drawing
//! * [`canvas`] – coverage canvas the glyphs are drawn onto
//! * [`emf`]    – the same picture as vector EMF (what Word/WPS prefer for OLE previews)
//! * [`png`]    – PNG encoder for the alpha mask
//! * [`svg`]    – vector SVG export

pub mod canvas;
pub mod emf;
pub mod font;
pub(crate) mod layout;
pub mod png;
pub mod svg;

use ab_glyph_rasterizer::{point, Rasterizer};

use crate::error::{Error, Result};
use crate::mathml::MathNode;
use canvas::Canvas;
use font::fonts;
use layout::{Item, LBox};

/// Pixels per typographic point in the generated image (288 dpi).
pub const PX_PER_PT: f32 = 8.0;
/// MathML attribute marking interactive empty placeholder leaf nodes during rendering.
pub const PLACEHOLDER_ATTR: &str = "data-eqntide-placeholder";

const MAX_PIXELS: usize = 6_000_000;
const MAX_WIDTH_PX: usize = 20_000;
pub(crate) const MIN_FONT_PT: f32 = 1.0;
pub(crate) const MAX_FONT_PT: f32 = 200.0;

/// A rendered equation picture and its size/baseline in points.
#[derive(Debug, Clone)]
pub struct Preview {
    /// PNG bytes (black on transparent).
    pub png: Vec<u8>,
    /// Image width in points.
    pub width_pt: f32,
    /// Image height in points.
    pub height_pt: f32,
    /// Distance from the baseline down to the bottom of the image, in points.
    pub depth_pt: f32,
}

/// Coverage alpha mask rasterized directly at an exact pixel budget.
#[derive(Debug, Clone)]
pub struct AlphaMask {
    /// Pixel width of the alpha buffer.
    pub width: u32,
    /// Pixel height of the alpha buffer.
    pub height: u32,
    /// Row-major 8-bit alpha coverage values.
    pub alpha: Vec<u8>,
}

/// Region in typographic points, relative to the preview image's top-left.
#[derive(Clone, Debug)]
pub struct HitRegion {
    /// Candidate token caret positions on the image x axis, in points.
    pub carets: Vec<f32>,
    /// Child-index path from the `<math>` root to the target [`MathNode`].
    pub path: Vec<usize>,
    /// Left edge in points relative to the preview image.
    pub x: f32,
    /// Top edge in points relative to the preview image.
    pub y: f32,
    /// Bounding box width in points.
    pub width: f32,
    /// Bounding box height in points.
    pub height: f32,
    /// Baseline y coordinate in points from the top of the preview image.
    pub baseline: f32,
}

/// Combined rendered equation preview and structural hit-testing geometry.
#[derive(Clone, Debug)]
pub struct InteractivePreview {
    /// Rendered PNG image and point dimensions.
    pub preview: Preview,
    /// Ordered interactive hit regions for AST nodes in the equation.
    pub regions: Vec<HitRegion>,
}

/// Size of the picture [`render_preview`] would produce, in points:
/// `(width, ascent, descent)` of the equation box (without padding).
pub fn measure(math: &MathNode, font_pt: f32) -> Result<(f32, f32, f32)> {
    let (layout_box, _) = layout::layout_math(math, font_pt)?;
    Ok((
        layout_box.w / PX_PER_PT,
        layout_box.asc / PX_PER_PT,
        layout_box.desc / PX_PER_PT,
    ))
}

/// Draw `math` (a `<math>` tree) at `font_pt` points per em.
pub fn render_preview(math: &MathNode, font_pt: f32) -> Result<Preview> {
    let (layout_box, em) = layout::layout_math(math, font_pt)?;
    rasterize(&layout_box, em)
}

/// Lay out `math` at standard proportions and scale its vector geometry directly
/// to fit `(max_w_px, max_h_px)` in exact device pixels (1 texel = 1 pixel).
pub fn render_alpha_fit(math: &MathNode, max_w_px: f32, max_h_px: f32) -> Result<AlphaMask> {
    render_alpha_scaled(math, None, max_w_px, max_h_px)
}

/// Lay out `math` at `target_em_px` pixels per em, scaling down only when its
/// bounds exceed `(max_w_px, max_h_px)`.
pub fn render_alpha_at(
    math: &MathNode,
    target_em_px: f32,
    max_w_px: f32,
    max_h_px: f32,
) -> Result<AlphaMask> {
    render_alpha_scaled(math, Some(target_em_px), max_w_px, max_h_px)
}

/// Raster and hit geometry are generated from the same layout, returning the raw alpha mask
/// directly without PNG Zlib compression overhead. `raster_scale` scales output pixel dimensions
/// (1.0 = full `PX_PER_PT` 576 DPI; smaller or larger values match target display pixels)
/// while keeping `Preview` point dimensions and `HitRegion` coordinates in standard points.
pub fn render_interactive_alpha_scaled(
    math: &MathNode,
    font_pt: f32,
    raster_scale: f32,
) -> Result<(AlphaMask, InteractivePreview)> {
    render_interactive_alpha_inner(math, font_pt, raster_scale, None)
}

/// Variant of [`render_interactive_alpha_scaled`] that also clamps `raster_scale` so the
/// resulting alpha mask never exceeds `max_side_px` on either axis or `MAX_PIXELS` overall.
pub fn render_interactive_alpha_bounded(
    math: &MathNode,
    font_pt: f32,
    raster_scale: f32,
    max_side_px: u32,
) -> Result<(AlphaMask, InteractivePreview)> {
    render_interactive_alpha_inner(math, font_pt, raster_scale, Some(max_side_px))
}

fn render_interactive_alpha_inner(
    math: &MathNode,
    font_pt: f32,
    raster_scale: f32,
    max_side_px: Option<u32>,
) -> Result<(AlphaMask, InteractivePreview)> {
    let (mut layout_box, em) = layout::layout_math(math, font_pt)?;
    let font_set = fonts();
    let (min_x, max_x, min_y, max_y) = layout_box.ink_bounds(font_set);
    let asc = (-min_y).max(0.70 * em);
    let desc = max_y.max(0.22 * em);
    let left_extra = (-min_x).max(0.0);
    let right_extra = (max_x - layout_box.w).max(0.0);
    let (pad_x, pad_y) = (2.0f32, 2.0f32);
    let full_w_px = (layout_box.w + left_extra + right_extra + 2.0 * pad_x)
        .ceil()
        .max(1.0);
    let full_h_px = (asc + desc + 2.0 * pad_y).ceil().max(1.0);
    let origin_x = pad_x + left_extra;
    let origin_y = pad_y + asc;

    let mut paths = std::collections::HashMap::new();
    collect_node_paths(math, &mut vec![], &mut paths);

    let mut regions: Vec<HitRegion> = vec![];
    for hit in &layout_box.hits {
        let Some(path) = paths.get(&hit.key) else {
            continue;
        };
        let x = (origin_x + hit.x) / PX_PER_PT;
        let y = (origin_y + hit.y - hit.asc) / PX_PER_PT;
        let right = x + hit.w / PX_PER_PT;
        let bottom = y + (hit.asc + hit.desc) / PX_PER_PT;
        if let Some(region) = regions.iter_mut().find(|existing| &existing.path == path) {
            let max_right = (region.x + region.width).max(right);
            let max_bottom = (region.y + region.height).max(bottom);
            region.x = region.x.min(x);
            region.y = region.y.min(y);
            region.width = max_right - region.x;
            region.height = max_bottom - region.y;
            region.carets.extend(
                hit.carets
                    .iter()
                    .map(|caret| (origin_x + hit.x + caret) / PX_PER_PT),
            );
        } else {
            regions.push(HitRegion {
                carets: hit
                    .carets
                    .iter()
                    .map(|caret| (origin_x + hit.x + caret) / PX_PER_PT)
                    .collect(),
                path: path.clone(),
                x,
                y,
                width: right - x,
                height: bottom - y,
                baseline: (origin_y + hit.y) / PX_PER_PT,
            });
        }
    }
    regions.push(HitRegion {
        carets: vec![],
        path: vec![],
        x: origin_x / PX_PER_PT,
        y: (origin_y - layout_box.asc) / PX_PER_PT,
        width: layout_box.w / PX_PER_PT,
        height: (layout_box.asc + layout_box.desc) / PX_PER_PT,
        baseline: origin_y / PX_PER_PT,
    });
    for region in &mut regions {
        let is_text_positions = region
            .path
            .iter()
            .try_fold(math, |node, &index| node.children.get(index))
            .is_some_and(|node| {
                node.tag == "mtext" && region.carets.len() == node.text.chars().count() + 1
            });
        // Text offsets index the original characters, including zero-width combining marks.
        if !is_text_positions {
            region.carets.sort_by(f32::total_cmp);
            region
                .carets
                .dedup_by(|left, right| (*left - *right).abs() < 0.001);
        }
    }

    let requested_scale = if raster_scale.is_finite() {
        raster_scale.clamp(0.25, 4.0)
    } else {
        1.0
    };
    let scale = if requested_scale > 1.0 || max_side_px.is_some() {
        let side_limit = max_side_px
            .map_or(MAX_WIDTH_PX, |limit| (limit as usize).min(MAX_WIDTH_PX))
            .max(1) as f32;
        let usable_side = (side_limit - 2.0).max(1.0);
        let max_w_scale = usable_side / full_w_px.max(1.0);
        let max_h_scale = usable_side / full_h_px.max(1.0);
        let max_area_scale =
            ((MAX_PIXELS as f32 - 1.0) / (full_w_px * full_h_px).max(1.0)).sqrt() * 0.99;
        let max_fit = max_w_scale.min(max_h_scale).min(max_area_scale);
        if max_side_px.is_some() {
            requested_scale.min(max_fit).max(f32::MIN_POSITIVE)
        } else {
            requested_scale.min(max_fit).max(0.25)
        }
    } else {
        requested_scale
    };
    let (w_px, h_px, alpha) = if (scale - 1.0).abs() > 1e-4 {
        scale_layout_box(&mut layout_box, scale);
        rasterize_alpha(
            &layout_box,
            pad_x * scale,
            pad_y * scale,
            left_extra * scale,
            right_extra * scale,
            asc * scale,
            desc * scale,
        )?
    } else {
        rasterize_alpha(
            &layout_box,
            pad_x,
            pad_y,
            left_extra,
            right_extra,
            asc,
            desc,
        )?
    };

    let preview = Preview {
        png: Vec::new(),
        width_pt: full_w_px / PX_PER_PT,
        height_pt: full_h_px / PX_PER_PT,
        depth_pt: (desc + pad_y) / PX_PER_PT,
    };
    Ok((
        AlphaMask {
            width: w_px as u32,
            height: h_px as u32,
            alpha,
        },
        InteractivePreview { preview, regions },
    ))
}

/// Raster and hit geometry are generated from exactly the same layout.
/// Metadata is separate from drawing primitives and cannot change EMF/PNG output.
pub fn render_interactive(math: &MathNode, font_pt: f32) -> Result<InteractivePreview> {
    let (mask, mut interactive) = render_interactive_alpha_scaled(math, font_pt, 1.0)?;
    let ppm = (PX_PER_PT * 72.0 / 0.0254).round() as u32;
    interactive.preview.png = png::encode_alpha(mask.width, mask.height, &mask.alpha, ppm);
    Ok(interactive)
}

/// Validate that `font_pt` is finite and within `[MIN_FONT_PT, MAX_FONT_PT]`.
pub(crate) fn validate_font_pt(font_pt: f32) -> Result<f32> {
    if font_pt.is_finite() && (MIN_FONT_PT..=MAX_FONT_PT).contains(&font_pt) {
        Ok(font_pt)
    } else {
        Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("font_pt must be finite and between {MIN_FONT_PT} and {MAX_FONT_PT}"),
        )))
    }
}

fn render_alpha_scaled(
    math: &MathNode,
    target_em_px: Option<f32>,
    max_w_px: f32,
    max_h_px: f32,
) -> Result<AlphaMask> {
    if !max_w_px.is_finite() || !max_h_px.is_finite() || max_w_px <= 0.0 || max_h_px <= 0.0 {
        return Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "max_w_px and max_h_px must be finite positive numbers",
        )));
    }
    let (mut layout_box, em) = layout::layout_math(math, 12.0)?;
    let font_set = fonts();
    let (min_x, max_x, min_y, max_y) = layout_box.ink_bounds(font_set);
    let asc = (-min_y).max(0.70 * em);
    let desc = max_y.max(0.22 * em);
    let left_extra = (-min_x).max(0.0);
    let right_extra = (max_x - layout_box.w).max(0.0);
    let box_w = (layout_box.w + left_extra + right_extra).max(1.0);
    let box_h = (asc + desc).max(1.0);
    let pad = 1.0f32;
    let avail_w = (max_w_px - 2.0 * pad - 0.01).max(1.0);
    let avail_h = (max_h_px - 2.0 * pad - 0.01).max(1.0);
    let fit_scale = (avail_w / box_w).min(avail_h / box_h);
    let scale = match target_em_px {
        Some(target) if target.is_finite() && target > 0.0 => fit_scale.min(target / em),
        _ => fit_scale,
    };

    scale_layout_box(&mut layout_box, scale);

    let (w_px, h_px, alpha) = rasterize_alpha_ss(
        &layout_box,
        pad,
        pad,
        left_extra * scale,
        right_extra * scale,
        asc * scale,
        desc * scale,
        4,
    )?;
    Ok(AlphaMask {
        width: w_px as u32,
        height: h_px as u32,
        alpha,
    })
}

fn scale_layout_box(layout_box: &mut LBox, scale: f32) {
    layout_box.w *= scale;
    layout_box.asc *= scale;
    layout_box.desc *= scale;
    for item in &mut layout_box.items {
        match item {
            Item::Glyph { em, x, y, .. } => {
                *em *= scale;
                *x *= scale;
                *y *= scale;
            }
            Item::Poly(points) => {
                for (x, y) in points {
                    *x *= scale;
                    *y *= scale;
                }
            }
            Item::Contours(contours) => {
                for points in contours {
                    for (x, y) in points {
                        *x *= scale;
                        *y *= scale;
                    }
                }
            }
        }
    }
}

fn collect_node_paths(
    node: &MathNode,
    path: &mut Vec<usize>,
    paths: &mut std::collections::HashMap<usize, Vec<usize>>,
) {
    paths.insert(node as *const _ as usize, path.clone());
    for (i, child) in node.children.iter().enumerate() {
        path.push(i);
        collect_node_paths(child, path, paths);
        path.pop();
    }
}

fn rasterize(layout_box: &LBox, em: f32) -> Result<Preview> {
    let font_set = fonts();
    let (min_x, max_x, min_y, max_y) = layout_box.ink_bounds(font_set);
    let asc = (-min_y).max(0.70 * em);
    let desc = max_y.max(0.22 * em);
    let left_extra = (-min_x).max(0.0);
    let right_extra = (max_x - layout_box.w).max(0.0);
    let (pad_x, pad_y) = (2.0f32, 2.0f32);
    let (w_px, h_px, alpha) =
        rasterize_alpha(layout_box, pad_x, pad_y, left_extra, right_extra, asc, desc)?;
    let ppm = (PX_PER_PT * 72.0 / 0.0254).round() as u32;
    Ok(Preview {
        png: png::encode_alpha(w_px as u32, h_px as u32, &alpha, ppm),
        width_pt: w_px as f32 / PX_PER_PT,
        height_pt: h_px as f32 / PX_PER_PT,
        depth_pt: (desc + pad_y) / PX_PER_PT,
    })
}

fn rasterize_alpha(
    layout_box: &LBox,
    pad_x: f32,
    pad_y: f32,
    left_extra: f32,
    right_extra: f32,
    asc: f32,
    desc: f32,
) -> Result<(usize, usize, Vec<u8>)> {
    rasterize_alpha_ss(
        layout_box,
        pad_x,
        pad_y,
        left_extra,
        right_extra,
        asc,
        desc,
        2,
    )
}

#[allow(clippy::too_many_arguments)]
fn rasterize_alpha_ss(
    layout_box: &LBox,
    pad_x: f32,
    pad_y: f32,
    left_extra: f32,
    right_extra: f32,
    asc: f32,
    desc: f32,
    requested_ss: usize,
) -> Result<(usize, usize, Vec<u8>)> {
    let out_w = (layout_box.w + left_extra + right_extra + 2.0 * pad_x)
        .ceil()
        .max(1.0) as usize;
    let out_h = (asc + desc + 2.0 * pad_y).ceil().max(1.0) as usize;
    if out_w > MAX_WIDTH_PX || out_h > MAX_WIDTH_PX || out_w.saturating_mul(out_h) > MAX_PIXELS {
        return Err(Error::PreviewTooLarge {
            width: out_w,
            height: out_h,
        });
    }

    let ss = [requested_ss.max(1), 2, 1]
        .into_iter()
        .find(|&candidate| {
            let ss_w = out_w.saturating_mul(candidate);
            let ss_h = out_h.saturating_mul(candidate);
            ss_w <= MAX_WIDTH_PX && ss_w.saturating_mul(ss_h) <= MAX_PIXELS
        })
        .unwrap_or(1);

    let ss_f = ss as f32;
    let w_px = out_w * ss;
    let h_px = out_h * ss;
    let (origin_x, origin_y) = ((pad_x + left_extra) * ss_f, (pad_y + asc) * ss_f);
    let mut canvas = if ss >= 2 {
        Canvas::new_union(w_px, h_px)
    } else {
        Canvas::new(w_px, h_px)
    };
    draw_items_to_canvas(
        &layout_box.items,
        origin_x,
        origin_y,
        ss_f,
        ss >= 2,
        &mut canvas,
    );

    let alpha: Vec<u8> = if ss == 1 {
        canvas
            .cov
            .iter()
            .map(|cov| (cov * 255.0 + 0.5) as u8)
            .collect()
    } else {
        let inv_area = 1.0 / (ss * ss) as f32;
        let mut downsampled = Vec::with_capacity(out_w * out_h);
        for out_y in 0..out_h {
            let base_y = out_y * ss;
            for out_x in 0..out_w {
                let base_x = out_x * ss;
                let mut sum = 0.0f32;
                for sub_y in 0..ss {
                    let row_start = (base_y + sub_y) * w_px + base_x;
                    for sub_x in 0..ss {
                        sum += canvas.cov[row_start + sub_x];
                    }
                }
                downsampled.push((sum * inv_area * 255.0 + 0.5).min(255.0) as u8);
            }
        }
        downsampled
    };
    Ok((out_w, out_h, alpha))
}

fn draw_items_to_canvas(
    items: &[Item],
    origin_x: f32,
    origin_y: f32,
    scale: f32,
    isolate_polys: bool,
    canvas: &mut Canvas,
) {
    let font_set = fonts();
    let w_px = canvas.w;
    let h_px = canvas.h;
    let mut rasterizer: Option<Rasterizer> = None;

    for item in items {
        match item {
            Item::Glyph {
                ch,
                face,
                em,
                x,
                y,
                ssty,
            } => font_set.draw_styled(
                *face,
                *ch,
                *em * scale,
                origin_x + x * scale,
                origin_y + y * scale,
                canvas,
                *ssty,
            ),
            Item::Poly(points) => {
                if points.len() < 3 {
                    continue;
                }
                let mut shifted: Vec<(f32, f32)> = points
                    .iter()
                    .map(|(px, py)| (origin_x + px * scale, origin_y + py * scale))
                    .collect();
                if signed_area(&shifted) < 0.0 {
                    shifted.reverse();
                }
                if isolate_polys {
                    rasterize_contours_into_canvas(&[shifted], w_px, h_px, canvas);
                } else {
                    let target_ras = rasterizer.get_or_insert_with(|| Rasterizer::new(w_px, h_px));
                    for idx in 0..shifted.len() {
                        let (start, end) = (shifted[idx], shifted[(idx + 1) % shifted.len()]);
                        target_ras.draw_line(point(start.0, start.1), point(end.0, end.1));
                    }
                }
            }
            Item::Contours(contours) => {
                let mut shifted: Vec<Vec<(f32, f32)>> = contours
                    .iter()
                    .filter(|points| points.len() >= 3)
                    .map(|points| {
                        points
                            .iter()
                            .map(|(px, py)| (origin_x + px * scale, origin_y + py * scale))
                            .collect()
                    })
                    .collect();
                if shifted.is_empty() {
                    continue;
                }
                // Orient by the largest-magnitude contour so inner holes keep
                // their opposite winding and subtract cleanly instead of filling.
                let outer_area = shifted
                    .iter()
                    .map(|poly| signed_area(poly))
                    .max_by(|left, right| left.abs().total_cmp(&right.abs()))
                    .unwrap_or(0.0);
                if outer_area < 0.0 {
                    for poly in &mut shifted {
                        poly.reverse();
                    }
                }
                rasterize_contours_into_canvas(&shifted, w_px, h_px, canvas);
            }
        }
    }
    if let Some(target_ras) = rasterizer {
        target_ras.for_each_pixel(|idx, alpha_val| {
            let px = (idx % w_px) as i64;
            let py = (idx / w_px) as i64;
            canvas.add(px, py, alpha_val);
        });
    }
}

fn rasterize_contours_into_canvas(
    contours: &[Vec<(f32, f32)>],
    w_px: usize,
    h_px: usize,
    canvas: &mut Canvas,
) {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for poly in contours {
        for &(px, py) in poly {
            min_x = min_x.min(px);
            max_x = max_x.max(px);
            min_y = min_y.min(py);
            max_y = max_y.max(py);
        }
    }
    let bx0 = (min_x.floor().max(0.0) as usize).min(w_px);
    let by0 = (min_y.floor().max(0.0) as usize).min(h_px);
    let bx1 = (max_x.ceil().max(0.0) as usize).min(w_px);
    let by1 = (max_y.ceil().max(0.0) as usize).min(h_px);
    if bx1 <= bx0 || by1 <= by0 {
        return;
    }
    let box_w = bx1 - bx0;
    let box_h = by1 - by0;
    let (fx0, fy0) = (bx0 as f32, by0 as f32);
    let mut sub_ras = Rasterizer::new(box_w, box_h);
    for poly in contours {
        for idx in 0..poly.len() {
            let (start, end) = (poly[idx], poly[(idx + 1) % poly.len()]);
            sub_ras.draw_line(
                point(start.0 - fx0, start.1 - fy0),
                point(end.0 - fx0, end.1 - fy0),
            );
        }
    }
    sub_ras.for_each_pixel(|idx, alpha_val| {
        let local_x = idx % box_w;
        let local_y = idx / box_w;
        canvas.add((bx0 + local_x) as i64, (by0 + local_y) as i64, alpha_val);
    });
}

fn signed_area(points: &[(f32, f32)]) -> f32 {
    (0..points.len())
        .map(|i| {
            let (curr, next) = (points[i], points[(i + 1) % points.len()]);
            curr.0 * next.1 - next.0 * curr.1
        })
        .sum()
}

#[cfg(test)]
mod interactive_tests;
