//! Resolve visual selection boundaries and map them to MathML children.

use super::{is_effectively_empty, Caret, Editor, MathNode, Node, NodeId};

/// Storage bounds plus exact visual slots for roots and multiscripts.
pub(super) struct Selection {
    /// Container and half-open storage range.
    pub(super) bounds: (NodeId, usize, usize),
    slots: Option<Vec<usize>>,
}

impl Selection {
    /// Visit only selected slots, skipping structural markers.
    pub(super) fn indices(&self) -> impl Iterator<Item = usize> + '_ {
        let (_, start, end) = self.bounds;
        let contiguous = if self.slots.is_none() {
            start..end
        } else {
            0..0
        };
        contiguous.chain(self.slots.iter().flatten().copied())
    }
}

impl Editor {
    /// Returns the normalized `(container_id, start, end)` selection range, expanding
    /// cross-container selections to whole children of their lowest common ancestor
    /// while respecting leading/trailing token boundaries.
    pub fn selection_span(&self) -> Option<(NodeId, usize, usize)> {
        Some(self.selection_details()?.bounds)
    }

    /// Resolve visual endpoints without expanding disjoint slots into a storage slice.
    pub(super) fn selection_details(&self) -> Option<Selection> {
        let mut anchor = self.state.anchor?;
        let mut head = self.caret();
        let text_endpoint = |outside: Caret, inside: Caret| -> Option<Caret> {
            let text_node = self.node(inside.node).filter(|node| node.tag == "mtext")?;
            let row = self.node(outside.node).filter(|node| node.is_row())?;
            let index = row
                .children
                .iter()
                .position(|child| child.id == text_node.id)?;
            let offset = if outside.offset == index {
                0
            } else if outside.offset == index + 1 {
                text_node.text.chars().count()
            } else {
                return None;
            };
            Some(Caret {
                node: text_node.id,
                offset,
            })
        };
        if let Some(endpoint) = text_endpoint(anchor, head) {
            anchor = endpoint;
        } else if let Some(endpoint) = text_endpoint(head, anchor) {
            head = endpoint;
        }
        if anchor == head {
            return None;
        }
        if anchor.node == head.node {
            let node = self.node(head.node)?;
            let max_offset = if node.is_token() {
                node.text.chars().count()
            } else {
                node.children.len()
            };
            let start = anchor.offset.min(head.offset).min(max_offset);
            let end = anchor.offset.max(head.offset).min(max_offset);
            if start >= end {
                return None;
            }
            let slots = visual_slot_order(node).map(|order| {
                order
                    .into_iter()
                    .filter(|index| (start..end).contains(index))
                    .collect::<Vec<_>>()
            });
            if slots.as_ref().is_some_and(Vec::is_empty) {
                return None;
            }
            return Some(Selection {
                bounds: (head.node, start, end),
                slots,
            });
        }
        let anchor_path = self.path(anchor.node)?;
        let head_path = self.path(head.node)?;
        let common_depth = anchor_path
            .iter()
            .zip(&head_path)
            .take_while(|(left, right)| left == right)
            .count();
        let parent = self.root().at(&anchor_path[..common_depth]);
        let order = visual_slot_order(parent);
        let count = order.as_ref().map_or(parent.children.len(), Vec::len);
        let endpoint = |caret: Caret, path: &[usize]| -> Option<(usize, usize)> {
            let Some(&raw) = path.get(common_depth) else {
                let boundary = caret.offset.min(count);
                return Some((boundary, boundary));
            };
            let index = match &order {
                Some(slots) => slots.iter().position(|&slot| slot == raw)?,
                None => raw,
            };
            let child = parent.children.get(raw)?;
            let tail = &path[common_depth + 1..];
            if is_at_leading_edge(child, tail, caret.offset) {
                Some((index, index))
            } else if is_at_trailing_edge(child, tail, caret.offset) {
                Some((index + 1, index + 1))
            } else {
                Some((index, index + 1))
            }
        };
        let (anchor_lo, anchor_hi) = endpoint(anchor, &anchor_path)?;
        let (head_lo, head_hi) = endpoint(head, &head_path)?;
        let start = anchor_lo.min(head_lo);
        let end = anchor_hi.max(head_hi);
        if start >= end {
            return None;
        }
        let slots = order.map(|order| order[start..end].to_vec());
        let bounds = match &slots {
            Some(indices) => (
                parent.id,
                *indices.iter().min()?,
                *indices.iter().max()? + 1,
            ),
            None => (parent.id, start, end),
        };
        Some(Selection { bounds, slots })
    }

    /// Exports the currently selected slice as a [`MathNode`], or `None` if nothing is selected.
    pub fn selected_math(&self) -> Option<MathNode> {
        let selection = self.selection_details()?;
        let (id, start, end) = selection.bounds;
        let node = self.node(id)?;
        if node.is_token() {
            let char_count = node.text.chars().count();
            let start = start.min(char_count);
            let end = end.min(char_count);
            if start >= end {
                return None;
            }
            let mut result = node.to_math_node();
            result.text = node.text.chars().skip(start).take(end - start).collect();
            Some(result)
        } else {
            Some(MathNode::with_children(
                "mrow",
                selection
                    .indices()
                    .map(|index| node.children[index].to_math_node())
                    .collect(),
            ))
        }
    }

    /// Returns the selected child IDs in visual order for highlight rendering.
    pub fn selected_ids(&self) -> Vec<NodeId> {
        let Some(selection) = self.selection_details() else {
            return vec![];
        };
        let id = selection.bounds.0;
        let Some(node) = self.node(id) else {
            return vec![];
        };
        if node.is_token() {
            vec![id]
        } else {
            selection
                .indices()
                .map(|index| node.children[index].id)
                .collect()
        }
    }
}

/// Returns `true` if a caret located inside `node` along `path_tail` lies on the visual
/// leading boundary immediately before `node`, so `node` itself has not been crossed.
fn is_at_leading_edge(node: &Node, path_tail: &[usize], offset: usize) -> bool {
    if is_effectively_empty(node) {
        return false;
    }
    if let Some((&child_idx, rest)) = path_tail.split_first() {
        child_idx == 0
            && has_transparent_edge(node)
            && node
                .children
                .get(child_idx)
                .is_some_and(|child| is_at_leading_edge(child, rest, offset))
    } else if node.is_token() {
        !node.text.is_empty() && offset == 0
    } else if node.is_row() && node.tag != "msqrt" {
        offset == 0
    } else {
        false
    }
}

/// Returns `true` if a caret located inside `node` along `path_tail` lies on the visual
/// trailing boundary immediately after `node`.
fn is_at_trailing_edge(node: &Node, path_tail: &[usize], offset: usize) -> bool {
    if is_effectively_empty(node) {
        return false;
    }
    if let Some((&child_idx, rest)) = path_tail.split_first() {
        child_idx + 1 == node.children.len()
            && has_transparent_edge(node)
            && node
                .children
                .get(child_idx)
                .is_some_and(|child| is_at_trailing_edge(child, rest, offset))
    } else if node.is_token() {
        let char_len = node.text.chars().count();
        char_len > 0 && offset == char_len
    } else if node.is_row() && node.tag != "msqrt" {
        offset == node.children.len()
    } else {
        false
    }
}

/// Returns the visual left-to-right order of editable child indices for structures
/// whose MathML child storage order differs from visual traversal order.
fn visual_slot_order(parent: &Node) -> Option<Vec<usize>> {
    match parent.tag.as_str() {
        "mroot" => {
            let mut order = Vec::with_capacity(parent.children.len());
            if parent.children.len() > 1 {
                order.push(1);
            }
            if !parent.children.is_empty() {
                order.push(0);
            }
            order.extend(2..parent.children.len());
            Some(order)
        }
        "mmultiscripts" => {
            if parent.children.is_empty() {
                return Some(Vec::new());
            }
            let scripts = &parent.children[1..];
            let split = scripts.iter().position(|child| child.tag == "mprescripts");
            let (post_end, pre_start) = match split {
                Some(mp_offset) => (1 + mp_offset, 1 + mp_offset + 1),
                None => (parent.children.len(), parent.children.len()),
            };
            let mut order = Vec::with_capacity(parent.children.len());
            for (idx, child) in parent.children.iter().enumerate().skip(pre_start) {
                if !matches!(child.tag.as_str(), "none" | "mprescripts") {
                    order.push(idx);
                }
            }
            if !matches!(parent.children[0].tag.as_str(), "none" | "mprescripts") {
                order.push(0);
            }
            for (idx, child) in parent.children.iter().enumerate().take(post_end).skip(1) {
                if !matches!(child.tag.as_str(), "none" | "mprescripts") {
                    order.push(idx);
                }
            }
            Some(order)
        }
        _ => None,
    }
}

/// Returns `true` if `node`'s outer leading/trailing edge aligns directly with its outer child.
fn has_transparent_edge(node: &Node) -> bool {
    (node.is_row() && node.tag != "msqrt")
        || matches!(
            node.tag.as_str(),
            "mstyle" | "mpadded" | "mphantom" | "msup" | "msub" | "msubsup"
        )
}
