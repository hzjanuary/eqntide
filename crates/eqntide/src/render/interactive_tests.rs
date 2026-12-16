use super::*;
use std::io::Read;

fn decode_indexed_alpha_png(png: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut pos = 8usize;
    let mut width = 0usize;
    let mut height = 0usize;
    let mut idat = Vec::new();
    while pos + 12 <= png.len() {
        let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
        let kind = &png[pos + 4..pos + 8];
        let data = &png[pos + 8..pos + 8 + len];
        if kind == b"IHDR" {
            width = u32::from_be_bytes(data[0..4].try_into().unwrap()) as usize;
            height = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
        } else if kind == b"IDAT" {
            idat.extend_from_slice(data);
        }
        pos += 12 + len;
    }
    let mut raw = Vec::new();
    flate2::read::ZlibDecoder::new(&idat[..])
        .read_to_end(&mut raw)
        .unwrap();
    let stride = width + 1;
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        let filter_type = raw[y * stride];
        let row = &raw[y * stride + 1..(y + 1) * stride];
        for x in 0..width {
            let left = if x > 0 { out[y * width + x - 1] } else { 0 };
            let up = if y > 0 { out[(y - 1) * width + x] } else { 0 };
            let upper_left = if x > 0 && y > 0 {
                out[(y - 1) * width + x - 1]
            } else {
                0
            };
            let val = match filter_type {
                0 => row[x],
                1 => row[x].wrapping_add(left),
                2 => row[x].wrapping_add(up),
                3 => row[x].wrapping_add((((left as u16) + (up as u16)) / 2) as u8),
                4 => {
                    let pred = left as i32 + up as i32 - upper_left as i32;
                    let dist_left = (pred - left as i32).abs();
                    let dist_up = (pred - up as i32).abs();
                    let dist_ul = (pred - upper_left as i32).abs();
                    let paeth = if dist_left <= dist_up && dist_left <= dist_ul {
                        left
                    } else if dist_up <= dist_ul {
                        up
                    } else {
                        upper_left
                    };
                    row[x].wrapping_add(paeth)
                }
                _ => unreachable!(),
            };
            out[y * width + x] = val;
        }
    }
    (width, height, out)
}

#[test]
fn fraction_hit_regions_share_the_raster_coordinate_system() {
    let math =
        MathNode::parse("<math><mfrac><mi>a</mi><msup><mi>b</mi><mn>2</mn></msup></mfrac></math>")
            .unwrap();
    let interactive = render_interactive(&math, 12.0).unwrap();
    assert_eq!(
        interactive.preview.png,
        render_preview(&math, 12.0).unwrap().png
    );
    let numerator = interactive
        .regions
        .iter()
        .find(|region| region.path == [0, 0])
        .unwrap();
    let denominator = interactive
        .regions
        .iter()
        .find(|region| region.path == [0, 1])
        .unwrap();
    assert!(numerator.baseline < denominator.baseline);
    for region in &interactive.regions {
        assert!(region.x.is_finite() && region.y.is_finite());
    }
}

#[test]
fn proportional_text_has_glyph_based_caret_positions() {
    let math = MathNode::parse("<math><mtext>Wi</mtext></math>").unwrap();
    let preview = render_interactive(&math, 12.0).unwrap();
    let region = preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .unwrap();
    assert_eq!(region.carets.len(), 3);
    assert!(region.carets[1] - region.carets[0] > region.carets[2] - region.carets[1]);
}

#[test]
fn text_caret_positions_include_spaces_and_combining_marks() {
    let math = MathNode::parse("<math><mtext>e\u{0302}\u{0301} x</mtext></math>").unwrap();
    let preview = render_interactive(&math, 12.0).unwrap();
    let region = preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .unwrap();
    assert_eq!(region.carets.len(), 6);
    assert!(region.carets[4] > region.carets[3]);
}

#[test]
fn standalone_text_spaces_advance_layout_and_emf() {
    use font::Face;

    let empty = MathNode::new("math");
    let blank_emf = emf::render_emf(&empty, 12.0).unwrap();
    for ch in [' ', '\u{00A0}'] {
        let math = MathNode::with_children("math", vec![MathNode::leaf("mtext", &ch.to_string())]);
        let (layout_box, em) = layout::layout_math(&math, 12.0).unwrap();
        let advance = fonts().advance(Face::Text, ch, em);
        assert!(advance > 0.0);
        assert_eq!(layout_box.w, advance);
        assert!(emf::render_emf(&math, 12.0).unwrap().width_pt > blank_emf.width_pt);
    }
}

#[test]
fn unit_with_trailing_space_uses_text_glyph_and_advance() {
    use font::Face;

    for (ch, space) in [('m', ' '), ('s', '\u{00A0}')] {
        let math = MathNode::with_children(
            "math",
            vec![MathNode::leaf("mtext", &format!("{ch}{space}"))],
        );
        let (layout_box, em) = layout::layout_math(&math, 12.0).unwrap();
        assert!(matches!(
            layout_box.items.first(),
            Some(Item::Glyph { ch: glyph, face: Face::Text, .. }) if *glyph == ch
        ));
        let expected = fonts().advance(Face::Text, ch, em) + fonts().advance(Face::Text, space, em);
        assert!((layout_box.w - expected).abs() < 0.0001);
    }
}

fn integral_regions(xml: &str) -> (HitRegion, HitRegion, HitRegion) {
    let preview = render_interactive(&MathNode::parse(xml).unwrap(), 12.0).unwrap();
    let find = |path: &[usize]| {
        preview
            .regions
            .iter()
            .find(|region| region.path == path)
            .unwrap()
            .clone()
    };
    (find(&[0, 0]), find(&[0, 1]), find(&[0, 2]))
}

#[test]
fn integral_under_over_regions_are_above_and_below_the_operator() {
    let (base, lo, hi) =
        integral_regions("<math><munderover><mo>∫</mo><mi>a</mi><mi>b</mi></munderover></math>");
    assert!(hi.y + hi.height < base.y);
    assert!(lo.y > base.y + base.height);
    assert!(hi.x < base.x + base.width);
    assert!(lo.x < base.x + base.width);
}

#[test]
fn integral_layout_honors_explicit_word_limit_placement() {
    let (base, lo, hi) = integral_regions(
        r#"<math><munderover data-limloc="subSup"><mo>∫</mo><mi>a</mi><mi>b</mi></munderover></math>"#,
    );
    assert!(lo.x > base.x + base.width - 0.5);
    assert!(hi.x > base.x + base.width - 0.5);
    let (base, lo, hi) = integral_regions(
        r#"<math><msubsup data-limloc="undOvr"><mo>∫</mo><mi>a</mi><mi>b</mi></msubsup></math>"#,
    );
    assert!(hi.y + hi.height < base.y);
    assert!(lo.y > base.y + base.height);
}

#[test]
fn hollow_double_arrow_preserves_transparent_interior() {
    for (latex, band_end_ratio) in [
        (r"\overaccent{⇔}{x}", 0.45),
        (r"\overset{a}{\Leftrightarrow}", 1.0),
    ] {
        let math = crate::latex::parse_latex_to_mathml(latex).unwrap();
        let preview = render_preview(&math, 14.0).unwrap();
        let (width, height, alpha) = decode_indexed_alpha_png(&preview.png);
        let col = width / 2;
        let y_max = ((height as f32) * band_end_ratio) as usize;
        // Scan down the middle column of the arrow band: expect two ink peaks
        // (upper shaft and lower shaft) separated by transparent pixels (alpha == 0).
        let col_samples: Vec<u8> = (0..y_max).map(|y| alpha[y * width + col]).collect();
        let mut ink_runs = 0usize;
        let mut has_hollow_gap = false;
        let mut in_ink = false;
        let mut seen_first_run = false;
        for &alpha_val in &col_samples {
            if alpha_val >= 200 {
                if !in_ink {
                    in_ink = true;
                    ink_runs += 1;
                }
            } else {
                if in_ink {
                    in_ink = false;
                    seen_first_run = true;
                }
                if seen_first_run && ink_runs == 1 && alpha_val == 0 {
                    has_hollow_gap = true;
                }
            }
        }
        assert!(
            ink_runs >= 2 && has_hollow_gap,
            "{latex}: expected two horizontal shaft walls with a transparent hollow gap at x={col}, ys={col_samples:?}"
        );
    }
}

#[test]
fn arrow_and_extender_share_vertical_axis() {
    let font_set = fonts();
    let axis_of = |ch: char| -> f32 {
        let polys = font_set.glyph_polys(font::Face::Symbol, ch, 100.0, 100.0, 0.0, 0.0);
        let (min_y, max_y) = polys
            .iter()
            .flatten()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &(_, y)| {
                (lo.min(y), hi.max(y))
            });
        -(min_y + max_y) / 2.0
    };
    let mid_arrow = axis_of('\u{2192}');
    let mid_ext = axis_of('\u{23AF}');
    assert!(
        (mid_arrow - mid_ext).abs() < 1.0 && (mid_arrow - 25.9).abs() < 1.0,
        "arrow axis ({mid_arrow}) and extender axis ({mid_ext}) should match (~25.9px at 100px em)"
    );
}

#[test]
fn render_alpha_at_caps_short_symbols_without_upscaling() {
    let star = MathNode::with_children("math", vec![MathNode::leaf("mo", "★")]);
    let alpha = MathNode::with_children("math", vec![MathNode::leaf("mi", "α")]);
    let frac = crate::latex::parse_latex_to_mathml(r"\frac{x}{y}").unwrap();

    let fit_star = render_alpha_fit(&star, 54.0, 32.0).unwrap();
    let at_star = render_alpha_at(&star, 15.0, 54.0, 32.0).unwrap();
    let at_alpha = render_alpha_at(&alpha, 15.0, 54.0, 32.0).unwrap();
    let at_frac = render_alpha_at(&frac, 15.0, 54.0, 32.0).unwrap();

    assert!(at_star.height < fit_star.height);
    assert!(at_star.height <= 20 && at_alpha.height <= 20);
    assert!((at_star.height as i32 - at_alpha.height as i32).abs() <= 2);
    assert!(at_frac.width <= 54 && at_frac.height <= 32);
    assert!(at_star.alpha.iter().any(|&alpha_val| alpha_val > 0));
    assert!(at_alpha.alpha.iter().any(|&alpha_val| alpha_val > 0));
    assert!(at_frac.alpha.iter().any(|&alpha_val| alpha_val > 0));
}

#[test]
fn palette_arrow_and_integral_shafts_have_uniform_coverage() {
    // Palette thumbnail for `\overset{□}{\rightarrow}`: column alpha sums across the
    // horizontal shaft must remain uniform instead of spiking 2x where pieces overlap.
    let arrow = crate::catalog::preview_template(r"\overset{#?}{\rightarrow}").unwrap();
    let mask = render_alpha_at(&arrow, 17.0, 40.0, 26.0).unwrap();
    let width = mask.width as usize;
    let height = mask.height as usize;
    // Shaft sits below the top placeholder box (lower ~40% of the icon).
    let shaft_y_start = (height * 58) / 100;
    let shaft_cols: Vec<u32> = (2..width.saturating_sub(6))
        .map(|col| {
            (shaft_y_start..height)
                .map(|row| u32::from(mask.alpha[row * width + col]))
                .sum::<u32>()
        })
        .filter(|&col_sum| col_sum > 0)
        .collect();
    let min_col = *shaft_cols.iter().min().unwrap();
    let max_col = *shaft_cols.iter().max().unwrap();
    assert!(
        max_col <= min_col + 25,
        "arrow shaft column coverage varies too wildly (min={min_col}, max={max_col}, cols={shaft_cols:?})"
    );

    // Palette thumbnail for `\int`: middle stem join must not produce a brighter knot.
    let integral = crate::catalog::preview_template(r"\int").unwrap();
    let int_mask = render_alpha_at(&integral, 17.0, 40.0, 26.0).unwrap();
    let int_w = int_mask.width as usize;
    let int_h = int_mask.height as usize;
    let stem_rows: Vec<u32> = (int_h / 3..(int_h * 2) / 3)
        .map(|row| {
            (0..int_w)
                .map(|col| u32::from(int_mask.alpha[row * int_w + col]))
                .sum::<u32>()
        })
        .collect();
    let min_row = *stem_rows.iter().min().unwrap();
    let max_row = *stem_rows.iter().max().unwrap();
    assert!(
        max_row <= min_row + 30,
        "integral stem middle coverage spiked at joint (min={min_row}, max={max_row}, rows={stem_rows:?})"
    );
}

#[test]
fn root_region_y_aligns_with_tallest_child_relative_to_baseline() {
    let math = MathNode::with_children(
        "math",
        vec![
            MathNode::leaf("mi", "x"),
            MathNode::leaf("mo", "+"),
            MathNode::leaf("mn", "1"),
        ],
    );
    let preview = render_interactive(&math, 12.0).unwrap();
    let root = preview
        .regions
        .iter()
        .find(|region| region.path.is_empty())
        .unwrap();
    let plus = preview
        .regions
        .iter()
        .find(|region| region.path == [1])
        .unwrap();
    let num = preview
        .regions
        .iter()
        .find(|region| region.path == [2])
        .unwrap();
    assert!(
        (root.y - num.y).abs() < 0.05,
        "root y ({}) must align with tallest child top ({})",
        root.y,
        num.y
    );
    assert!(
        ((root.y + root.height) - (plus.y + plus.height)).abs() < 0.05,
        "root bottom ({}) must align with lowest child bottom ({})",
        root.y + root.height,
        plus.y + plus.height
    );
}

#[test]
fn unwrapped_top_level_mrow_emits_main_baseline_hit_region() {
    let math =
        MathNode::parse("<math><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow></math>").unwrap();
    let preview = render_interactive(&math, 12.0).unwrap();
    let root = preview
        .regions
        .iter()
        .find(|region| region.path.is_empty())
        .expect("missing root HitRegion");
    let top_mrow = preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .expect("missing unwrapped top-level <mrow> HitRegion at path [0]");
    let numerator = preview
        .regions
        .iter()
        .find(|region| region.path == [0, 0, 0])
        .expect("missing numerator HitRegion");
    let denominator = preview
        .regions
        .iter()
        .find(|region| region.path == [0, 0, 1])
        .expect("missing denominator HitRegion");

    assert!(
        (top_mrow.baseline - root.baseline).abs() < 0.05,
        "top-level <mrow> baseline ({}) must match main equation baseline ({}), not numerator ({})",
        top_mrow.baseline,
        root.baseline,
        numerator.baseline
    );
    assert!(
        numerator.baseline < top_mrow.baseline && top_mrow.baseline < denominator.baseline,
        "expected numerator ({}) < main baseline ({}) < denominator ({})",
        numerator.baseline,
        top_mrow.baseline,
        denominator.baseline
    );
    assert!(top_mrow.width > 0.0 && top_mrow.height > 0.0);

    let empty_wrapped = MathNode::parse("<math><mrow/></math>").unwrap();
    let empty_preview = render_interactive(&empty_wrapped, 12.0).unwrap();
    let empty_root = empty_preview
        .regions
        .iter()
        .find(|region| region.path.is_empty())
        .unwrap();
    let empty_mrow = empty_preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .expect("missing empty unwrapped <mrow> HitRegion at path [0]");
    assert!((empty_mrow.baseline - empty_root.baseline).abs() < 0.05);
}

#[test]
fn evaluation_bar_base_and_limits_have_distinct_hit_regions() {
    // 1. Trailing evaluation bar: `x|_{0}^{1}`
    let trailing =
        MathNode::parse("<math><mi>x</mi><msubsup><mo>|</mo><mn>0</mn><mn>1</mn></msubsup></math>")
            .unwrap();
    let trailing_preview = render_interactive(&trailing, 12.0).unwrap();
    let trailing_root = trailing_preview
        .regions
        .iter()
        .find(|region| region.path.is_empty())
        .unwrap();
    let base_x = trailing_preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .expect("missing base x HitRegion");
    let eval_struct = trailing_preview
        .regions
        .iter()
        .find(|region| region.path == [1])
        .expect("missing msubsup HitRegion");
    let bar = trailing_preview
        .regions
        .iter()
        .find(|region| region.path == [1, 0])
        .expect("missing evaluation bar <mo> HitRegion");
    let lower = trailing_preview
        .regions
        .iter()
        .find(|region| region.path == [1, 1])
        .expect("missing lower limit HitRegion");
    let upper = trailing_preview
        .regions
        .iter()
        .find(|region| region.path == [1, 2])
        .expect("missing upper limit HitRegion");

    assert!((bar.baseline - trailing_root.baseline).abs() < 0.05);
    assert!(bar.x >= base_x.x + base_x.width - 0.1);
    assert!(
        bar.x + bar.width <= lower.x + 0.05 && bar.x + bar.width <= upper.x + 0.05,
        "bar right edge ({}) must not swallow limit starts (lower={}, upper={})",
        bar.x + bar.width,
        lower.x,
        upper.x
    );
    assert!(bar.width < eval_struct.width);
    assert!(upper.baseline < bar.baseline && bar.baseline < lower.baseline);

    // 2. Fenced evaluation-bar base row: `\left. x \right|_{0}^{1}`
    let fenced = MathNode::parse(
        r#"<math><msubsup><mrow><mo form="prefix" stretchy="true"></mo><mi>x</mi><mo form="postfix" stretchy="true">|</mo></mrow><mn>0</mn><mn>1</mn></msubsup></math>"#,
    )
    .unwrap();
    let fenced_preview = render_interactive(&fenced, 12.0).unwrap();
    let fenced_root = fenced_preview
        .regions
        .iter()
        .find(|region| region.path.is_empty())
        .unwrap();
    let base_row = fenced_preview
        .regions
        .iter()
        .find(|region| region.path == [0, 0])
        .expect("missing fenced eval-bar base <mrow> HitRegion");
    let inner_x = fenced_preview
        .regions
        .iter()
        .find(|region| region.path == [0, 0, 1])
        .expect("missing inner x HitRegion");
    let fenced_bar = fenced_preview
        .regions
        .iter()
        .find(|region| region.path == [0, 0, 2])
        .expect("missing fenced eval-bar <mo> HitRegion");
    let fenced_lower = fenced_preview
        .regions
        .iter()
        .find(|region| region.path == [0, 1])
        .expect("missing fenced lower limit HitRegion");
    let fenced_upper = fenced_preview
        .regions
        .iter()
        .find(|region| region.path == [0, 2])
        .expect("missing fenced upper limit HitRegion");

    assert!(
        (base_row.baseline - fenced_root.baseline).abs() < 0.05,
        "fenced eval-bar base <mrow> baseline ({}) must match main baseline ({})",
        base_row.baseline,
        fenced_root.baseline
    );
    assert!(
        base_row.x + base_row.width <= fenced_lower.x + 0.05
            && base_row.x + base_row.width <= fenced_upper.x + 0.05,
        "base <mrow> right edge ({}) must not swallow limits (lower={}, upper={})",
        base_row.x + base_row.width,
        fenced_lower.x,
        fenced_upper.x
    );
    assert!(
        fenced_bar.x >= inner_x.x + inner_x.width - 0.1
            && fenced_bar.x + fenced_bar.width <= fenced_lower.x + 0.05
            && fenced_bar.x + fenced_bar.width <= fenced_upper.x + 0.05,
        "fenced bar [{}, {}] must sit strictly between inner_x right ({}) and limits ({}, {})",
        fenced_bar.x,
        fenced_bar.x + fenced_bar.width,
        inner_x.x + inner_x.width,
        fenced_lower.x,
        fenced_upper.x
    );
    assert!(fenced_upper.baseline < base_row.baseline && base_row.baseline < fenced_lower.baseline);
}

#[test]
fn whitespace_only_mtext_has_line_height_and_caret_positions() {
    for (text, expected_chars) in [
        ("\u{2009}", 1usize),
        ("  ", 2usize),
        ("\u{00A0}\u{2009}", 2usize),
    ] {
        let math = MathNode::with_children("math", vec![MathNode::leaf("mtext", text)]);
        let preview = render_interactive(&math, 12.0).unwrap();
        let region = preview
            .regions
            .iter()
            .find(|entry| entry.path == [0])
            .unwrap_or_else(|| panic!("missing HitRegion for whitespace mtext {text:?}"));

        assert!(
            region.width > 0.0,
            "whitespace mtext {text:?} must have positive width"
        );
        assert!(
            region.height > 0.0,
            "whitespace mtext {text:?} must have non-zero line height"
        );
        assert!(
            region.y < region.baseline && region.y + region.height > region.baseline,
            "whitespace mtext {text:?} box [{}, {}] must span baseline {}",
            region.y,
            region.y + region.height,
            region.baseline
        );
        assert_eq!(
            region.carets.len(),
            expected_chars + 1,
            "whitespace mtext {text:?} must emit char_count + 1 caret stops"
        );
        assert!((region.carets[0] - region.x).abs() < 0.01);
        assert!((*region.carets.last().unwrap() - (region.x + region.width)).abs() < 0.01);
        for window in region.carets.windows(2) {
            assert!(
                window[1] > window[0],
                "whitespace mtext {text:?} carets must strictly increase: {:?}",
                region.carets
            );
        }
    }

    // Also verify whitespace-only `<mtext>` laid out directly inside a structural slot.
    let in_frac = MathNode::with_children(
        "math",
        vec![MathNode::with_children(
            "mfrac",
            vec![
                MathNode::leaf("mtext", "\u{2009}"),
                MathNode::leaf("mn", "2"),
            ],
        )],
    );
    let frac_preview = render_interactive(&in_frac, 12.0).unwrap();
    let num_region = frac_preview
        .regions
        .iter()
        .find(|entry| entry.path == [0, 0])
        .expect("missing fraction numerator whitespace mtext HitRegion");
    assert!(num_region.height > 0.0 && num_region.width > 0.0);
    assert_eq!(num_region.carets.len(), 2);
}

#[test]
fn placeholder_marker_lays_out_as_baseline_aligned_cap_square_and_preserves_literal_square() {
    let font_pt = 12.0;
    let expected_height = 0.66 * font_pt;
    let expected_width = 0.74 * font_pt;

    // 1. Standalone placeholder `<math><mi data-eqntide-placeholder="true">□</mi></math>`:
    // cap-height 0.66em resting on baseline with 0.04em sidebearings (0.74em advance)
    // and zero drawn `U+25A1` ink.
    let root_placeholder = MathNode::parse(&format!(
        r#"<math><mi {PLACEHOLDER_ATTR}="true">□</mi></math>"#
    ))
    .unwrap();
    let (mask, preview) = render_interactive_alpha_scaled(&root_placeholder, font_pt, 1.0).unwrap();
    assert!(
        mask.alpha.iter().all(|&alpha| alpha == 0),
        "placeholder marker must not rasterize fallback U+25A1 ink"
    );
    let root_slot = preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .expect("missing placeholder HitRegion");
    assert!((root_slot.width - expected_width).abs() < 0.01);
    assert!((root_slot.height - expected_height).abs() < 0.01);
    assert!(
        (root_slot.y + root_slot.height - root_slot.baseline).abs() < 0.01,
        "placeholder bottom {} must rest on baseline {}",
        root_slot.y + root_slot.height,
        root_slot.baseline
    );

    // 2. Adjacent uppercase/accent framing `ABC + \widehat{□}` keeps baseline flush with `ABC`
    // and sizes `\widehat` around the placeholder box.
    let accented = MathNode::parse(&format!(
        r#"<math><mi>A</mi><mi>B</mi><mi>C</mi><mo>+</mo><mover accent="true"><mi {PLACEHOLDER_ATTR}="true">□</mi><mo stretchy="true">^</mo></mover></math>"#
    ))
    .unwrap();
    let accented_preview = render_interactive(&accented, font_pt).unwrap();
    let letter_a = accented_preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .unwrap();
    let hat_slot = accented_preview
        .regions
        .iter()
        .find(|region| region.path == [4, 0])
        .unwrap();
    let mover_region = accented_preview
        .regions
        .iter()
        .find(|region| region.path == [4])
        .unwrap();
    assert!((hat_slot.baseline - letter_a.baseline).abs() < 0.01);
    assert!((hat_slot.y + hat_slot.height - letter_a.baseline).abs() < 0.01);
    assert!((mover_region.width - expected_width).abs() < 0.01);

    // 3. Script and ScriptScript levels match STIXTwoMath ssty uppercase cap height
    // (0.71em at ssty=1, 0.74em at ssty=2) with 0.04em sidebearings.
    let constants = fonts().constants();
    let nested_scripts = MathNode::parse(&format!(
        r#"<math><msup><mi>H</mi><mi {PLACEHOLDER_ATTR}="true">□</mi></msup><msup><mi>H</mi><msup><mi>A</mi><mi {PLACEHOLDER_ATTR}="true">□</mi></msup></msup><msup><mi>H</mi><msup><mi>A</mi><mi>B</mi></msup></msup></math>"#
    ))
    .unwrap();
    let scripts_preview = render_interactive(&nested_scripts, font_pt).unwrap();
    let sup_slot = scripts_preview
        .regions
        .iter()
        .find(|region| region.path == [0, 1])
        .unwrap();
    let sup_sup_slot = scripts_preview
        .regions
        .iter()
        .find(|region| region.path == [1, 1, 1])
        .unwrap();
    let script_a = scripts_preview
        .regions
        .iter()
        .find(|region| region.path == [1, 1, 0])
        .unwrap();
    let script_script_b = scripts_preview
        .regions
        .iter()
        .find(|region| region.path == [2, 1, 1])
        .unwrap();
    let script_em = font_pt * constants.script_percent_scale_down;
    let script_script_em = font_pt * constants.script_script_percent_scale_down;
    assert!((sup_slot.width - 0.79 * script_em).abs() < 0.01);
    assert!((sup_slot.height - 0.71 * script_em).abs() < 0.01);
    assert!((sup_slot.height - script_a.height).abs() < 0.1);
    assert!((sup_sup_slot.width - 0.82 * script_script_em).abs() < 0.01);
    assert!((sup_sup_slot.height - 0.74 * script_script_em).abs() < 0.01);
    assert!((sup_sup_slot.height - script_script_b.height).abs() < 0.1);

    // 4. Literal `<mi>□</mi>` without `PLACEHOLDER_ATTR` preserves natural U+25A1 glyph rendering.
    let literal_square = MathNode::parse("<math><mi>□</mi></math>").unwrap();
    let (literal_mask, literal_preview) =
        render_interactive_alpha_scaled(&literal_square, font_pt, 1.0).unwrap();
    assert!(
        literal_mask.alpha.iter().any(|&alpha| alpha > 0),
        "literal <mi>□</mi> must keep drawing the U+25A1 glyph"
    );
    let literal_region = literal_preview
        .regions
        .iter()
        .find(|region| region.path == [0])
        .unwrap();
    assert!(literal_region.width > 0.85 * font_pt);
    assert!(literal_region.y + literal_region.height > literal_region.baseline + 0.10 * font_pt);
}

#[test]
fn interactive_alpha_scales_above_one_preserving_points_and_clamping_large_formulas() {
    let frac = MathNode::parse("<math><mfrac><mi>x</mi><mn>2</mn></mfrac></math>").unwrap();
    let (mask_1x, preview_1x) = render_interactive_alpha_scaled(&frac, 12.0, 1.0).unwrap();
    let (mask_2x, preview_2x) = render_interactive_alpha_scaled(&frac, 12.0, 2.0).unwrap();

    assert!(mask_2x.width >= mask_1x.width * 2 - 2);
    assert!(mask_2x.height >= mask_1x.height * 2 - 2);
    assert!((preview_2x.preview.width_pt - preview_1x.preview.width_pt).abs() < 1e-4);
    assert!((preview_2x.preview.height_pt - preview_1x.preview.height_pt).abs() < 1e-4);
    assert_eq!(preview_2x.regions.len(), preview_1x.regions.len());
    for (reg_1x, reg_2x) in preview_1x.regions.iter().zip(preview_2x.regions.iter()) {
        assert_eq!(reg_1x.path, reg_2x.path);
        assert!((reg_1x.x - reg_2x.x).abs() < 1e-4);
        assert!((reg_1x.y - reg_2x.y).abs() < 1e-4);
        assert!((reg_1x.width - reg_2x.width).abs() < 1e-4);
        assert!((reg_1x.height - reg_2x.height).abs() < 1e-4);
        assert!((reg_1x.baseline - reg_2x.baseline).abs() < 1e-4);
    }

    // Wide formula requested at high scale clamps within max_side_px and MAX_PIXELS.
    let wide_children = (0..60).map(|_| MathNode::leaf("mi", "M")).collect();
    let wide = MathNode::with_children("math", wide_children);
    let (bounded_mask, bounded_preview) =
        render_interactive_alpha_bounded(&wide, 12.0, 3.0, 1024).unwrap();
    assert!(bounded_mask.width <= 1024);
    assert!(bounded_mask.height <= 1024);
    assert!((bounded_mask.width as usize) * (bounded_mask.height as usize) <= MAX_PIXELS);
    assert!(bounded_preview.preview.width_pt > 0.0);
}

#[test]
fn render_and_measure_reject_invalid_font_sizes_and_non_finite_bounds() {
    let math = MathNode::parse("<math><mi>x</mi></math>").unwrap();
    for bad_pt in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -12.0,
        250.0,
    ] {
        assert!(
            measure(&math, bad_pt).is_err(),
            "measure must reject font_pt={bad_pt}"
        );
        assert!(
            render_preview(&math, bad_pt).is_err(),
            "render_preview must reject font_pt={bad_pt}"
        );
        assert!(
            render_interactive_alpha_scaled(&math, bad_pt, 1.0).is_err(),
            "render_interactive_alpha_scaled must reject font_pt={bad_pt}"
        );
    }
    assert!(render_alpha_fit(&math, f32::INFINITY, 100.0).is_err());
    assert!(render_alpha_fit(&math, 100.0, f32::NAN).is_err());
    assert!(render_alpha_fit(&math, 0.0, 100.0).is_err());
}
