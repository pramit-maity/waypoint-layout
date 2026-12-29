//! Cross-formatting-context work performed after normal flow.
use crate::Rect;
use blitz_dom::{BaseDocument, NodeId, RestyleHint, local_name};
use blitz_traits::time::Timestamp;

#[derive(Default)]
pub(super) struct Adjustments {
    overrides: Vec<(NodeId, &'static str, String)>,
    positions: Vec<(NodeId, taffy::Point<f32>, taffy::Point<f32>)>,
}
fn sizes(doc: &BaseDocument) -> Vec<(NodeId, f32, f32)> {
    doc.tree()
        .iter()
        .filter_map(|(id, n)| {
            if !n.is_element()
                || !n
                    .primary_styles()?
                    .get_box()
                    .get_container_type()
                    .is_size_container_type()
            {
                return None;
            }
            let l = n.unrounded_layout();
            Some((id, l.content_box_width(), l.content_box_height()))
        })
        .collect()
}

fn settle_queries(doc: &mut BaseDocument, time: Timestamp, warnings: &mut Vec<String>) {
    let mut prior = sizes(doc);
    if prior.is_empty() {
        return;
    }
    for _ in 0..8 {
        let root = doc.root_element().id;
        doc.get_node_mut(root)
            .unwrap()
            .set_restyle_hint(RestyleHint::restyle_subtree());
        doc.resolve_frame(time);
        let next = sizes(doc);
        if prior == next {
            return;
        }
        prior = next;
    }
    warnings.push("Container sizes continued changing after eight passes.".into());
}
fn length(doc: &BaseDocument, id: NodeId, key: &str, basis: f64) -> Option<f64> {
    let s = doc.resolved_style_value(id, key);
    if let Some(p) = s.strip_suffix('%') {
        return Some(basis * p.parse::<f64>().ok()? / 100.);
    }
    s.strip_suffix("px")?.parse::<f64>().ok()
}
fn movement(
    start: f64,
    size: f64,
    limit: (f64, f64),
    port: (f64, f64),
    before: Option<f64>,
    after: Option<f64>,
) -> f32 {
    let mut desired = start;
    if let Some(end) = after {
        desired = desired.min(port.1 - end - size).max(limit.0.min(start));
    }
    if let Some(inset) = before {
        desired = desired.max(port.0 + inset).min((limit.1 - size).max(start));
    }
    (desired - start) as f32
}
impl Adjustments {
    pub fn reset(&mut self, doc: &mut BaseDocument) {
        for (id, u, f) in self.positions.drain(..) {
            if let Some(node) = doc.get_node_mut(id) {
                node.unrounded_layout_mut().location = u;
                node.final_layout_mut().location = f;
            }
        }
        for (id, name, original) in self.overrides.drain(..).rev() {
            if doc.get_node(id).is_none() {
                continue;
            }
            if original.is_empty() {
                doc.remove_style_property(id, name)
            } else {
                doc.set_style_property(id, name, &original)
            }
        }
    }
    fn apply(&mut self, doc: &mut BaseDocument, time: Timestamp, edits: Vec<Edit>) {
        if edits.is_empty() {
            return;
        }
        for (key, prop, val) in edits {
            let before = doc
                .get_node(key)
                .and_then(|n| n.attr(local_name!("style")))
                .unwrap_or("");
            self.overrides
                .push((key, prop, doc.style_attr_get_property(before, prop)));
            doc.set_style_property(key, prop, &val);
        }
        doc.resolve_frame(time);
    }
    pub fn settle(&mut self, doc: &mut BaseDocument, time: Timestamp, warnings: &mut Vec<String>) {
        self.apply(doc, time, box_extensions(doc));
        settle_queries(doc, time, warnings);
        // Resolve definite subgrid tracks from the part of the parent grid
        // covered by this item. Keep the original cascade for the next resize.
        let mut targets = doc
            .tree()
            .iter()
            .filter_map(|(key, n)| {
                if !n.is_element() {
                    return None;
                }
                let axes = n.inherited_axes();
                if !axes[0] && !axes[1] {
                    return None;
                }
                Some((key, n.layout_parent.get()?, axes))
            })
            .collect::<Vec<_>>();
        for _ in 0..8 {
            if targets.is_empty() {
                break;
            }
            let mut next = Vec::new();
            let mut edits = Vec::new();
            for &(key, parent, axes) in &targets {
                if targets.iter().any(|v| v.0 == parent) {
                    next.push((key, parent, axes));
                    continue;
                }
                let Some(n) = doc.get_node(key) else { continue };
                let Some(data) = doc.get_node(parent).and_then(|p| p.element_data()) else {
                    continue;
                };
                let taffy::DetailedLayoutInfo::Grid(grid) = &data.detailed_layout_info else {
                    continue;
                };
                let layout = n.unrounded_layout();
                for (col, enabled) in axes.into_iter().enumerate() {
                    if !enabled {
                        continue;
                    }
                    let (info, coord, size, prop, gap) = if col == 0 {
                        (
                            &grid.columns,
                            layout.location.x,
                            layout.size.width,
                            "grid-template-columns",
                            "column-gap",
                        )
                    } else {
                        (
                            &grid.rows,
                            layout.location.y,
                            layout.size.height,
                            "grid-template-rows",
                            "row-gap",
                        )
                    };
                    let tracks = info
                        .positions
                        .iter()
                        .filter(|t| t.end > coord + 0.01 && t.start < coord + size - 0.01)
                        .take(2048)
                        .collect::<Vec<_>>();
                    if tracks.is_empty() {
                        continue;
                    }
                    let list = tracks
                        .iter()
                        .map(|t| format!("{}px", (t.end - t.start).max(0.)))
                        .collect::<Vec<_>>()
                        .join(" ");
                    edits.push((key, prop, list));
                    if tracks.len() > 1 && doc.resolved_style_value(key, gap) == "normal" {
                        edits.push((
                            key,
                            gap,
                            format!("{}px", (tracks[1].start - tracks[0].end).max(0.)),
                        ));
                    }
                }
            }
            if edits.is_empty() {
                break;
            }
            self.apply(doc, time, edits);
            targets = next;
        }
    }
    pub fn sticky(&mut self, doc: &mut BaseDocument) {
        let targets: Vec<_> = doc
            .tree()
            .iter()
            .filter_map(|(id, n)| {
                (n.is_element() && n.is_sticky_box() && n.has_boxes()).then_some(id)
            })
            .collect();
        for key in targets {
            let node = doc.get_node(key).unwrap();
            let Some(parent) = node.layout_parent.get() else {
                continue;
            };
            let Some(boundary) = doc.get_client_bounding_rect(parent).map(Rect::from) else {
                continue;
            };
            let Some(r) = doc.get_client_bounding_rect(key).map(Rect::from) else {
                continue;
            };
            let (w, h) = doc.viewport().logical_size();
            let mut port = Rect {
                x: 0.,
                y: 0.,
                width: w.into(),
                height: h.into(),
            };
            let mut ancestor = doc.get_node(parent);
            while let Some(n) = ancestor {
                if n.is_root_element() {
                    break;
                }
                if n.is_scroll_container()
                    && let Some(b) = doc.get_client_bounding_rect(n.id)
                {
                    port = b.into();
                    break;
                }
                ancestor = n.layout_parent.get().and_then(|p| doc.get_node(p));
            }
            let get = |k, b| length(doc, key, k, b);
            let dx = movement(
                r.x,
                r.width,
                (boundary.x, boundary.right()),
                (port.x, port.right()),
                get("left", port.width),
                get("right", port.width),
            );
            let dy = movement(
                r.y,
                r.height,
                (boundary.y, boundary.bottom()),
                (port.y, port.bottom()),
                get("top", port.height),
                get("bottom", port.height),
            );
            if dx == 0. && dy == 0. {
                continue;
            }
            let n = doc.get_node_mut(key).unwrap();
            self.positions.push((
                key,
                n.unrounded_layout().location,
                n.final_layout().location,
            ));
            let u = &mut n.unrounded_layout_mut().location;
            u.x += dx;
            u.y += dy;
            let f = &mut n.final_layout_mut().location;
            f.x += dx.round();
            f.y += dy.round();
        }
    }
}

type Edit = (NodeId, &'static str, String);

/// The host uses classic scrollbar metrics on the horizontal writing-mode path.
/// The stable gutter is outside the CSS padding and reduces available line width.
fn box_extensions(doc: &BaseDocument) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (id, n) in doc.tree().iter() {
        if !n.is_element() || !n.has_boxes() || n.primary_styles().is_none() {
            continue;
        }
        let style = |name: &str| doc.resolved_style_value(id, name);
        let gutter = style("--blitz-internal-scrollbar-gutter");
        let intrinsic = style("--blitz-internal-contain-intrinsic-size");
        if gutter.is_empty() && intrinsic.is_empty() {
            continue;
        }
        if style("writing-mode") != "horizontal-tb" {
            continue;
        }
        let g = gutter.split_ascii_whitespace().collect::<Vec<_>>();
        let both = matches!(
            g.as_slice(),
            ["both-edges", "stable"] | ["stable", "both-edges"]
        );
        if (both || g.as_slice() == ["stable"])
            && matches!(style("overflow-y").as_str(), "auto" | "scroll" | "hidden")
        {
            let width = match style("scrollbar-width").as_str() {
                "none" => 0.,
                "thin" => 8.,
                _ => 15.,
            };
            let rtl = style("direction") == "rtl";
            for (is_left, property) in [(true, "padding-left"), (false, "padding-right")] {
                if width > 0.
                    && (both || rtl == is_left)
                    && let Some(v) = length(doc, id, property, 0.)
                {
                    edits.push((id, property, format!("{}px", v + width)));
                }
            }
        }
        // In normal block flow an auto width already fills the available space.
        // A definite size always takes precedence over the fallback.
        if !intrinsic.is_empty()
            && n.automatic_block_size()
            && style("display") == "block"
            && style("contain")
                .split_ascii_whitespace()
                .any(|s| matches!(s, "strict" | "size"))
        {
            let dims = intrinsic
                .split_ascii_whitespace()
                .filter(|s| *s != "auto")
                .collect::<Vec<_>>();
            if let [v] | [_, v] = dims.as_slice()
                && let Some(css) = v.strip_suffix("px")
                && let Ok(px) = css.parse::<f64>()
                && px.is_finite()
                && px >= 0.
            {
                let border = if style("box-sizing") == "border-box" {
                    [
                        "border-top-width",
                        "border-bottom-width",
                        "padding-top",
                        "padding-bottom",
                    ]
                    .iter()
                    .filter_map(|key| length(doc, id, key, 0.))
                    .sum::<f64>()
                } else {
                    0.
                };
                edits.push((id, "height", format!("{}px", px + border)));
            }
        }
    }
    edits
}

impl Adjustments {
    pub fn anchors(&mut self, doc: &mut BaseDocument, time: Timestamp, warnings: &mut Vec<String>) {
        let anchors = crate::anchors::Anchors::collect(doc);
        let mut previous = Vec::new();
        for _ in 0..8 {
            let edits = anchors.edits(doc);
            if edits == previous {
                return;
            }
            previous = edits.clone();
            self.apply(doc, time, edits);
        }
        if previous != anchors.edits(doc) {
            warnings.push("Anchor positions did not settle in eight passes.".into())
        }
    }
}
