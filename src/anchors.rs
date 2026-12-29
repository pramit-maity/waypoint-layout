//! Resolve anchor-dependent positioned boxes after normal flow.
//!
//! Stylo owns parsing, substitution, logical-to-physical mapping and the
//! cascade. We evaluate its computed functions in the containing block's
//! coordinates, then feed the resulting lengths back through normal layout.
use crate::{Rect, geometry};
use blitz_dom::{BaseDocument, NodeId};
use std::collections::HashMap;

const PROPS: [&str; 14] = [
    "left",
    "right",
    "top",
    "bottom",
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
];

#[derive(Default)]
pub(crate) struct Anchors {
    names: HashMap<String, Vec<NodeId>>,
    order: HashMap<NodeId, usize>,
    /// Scoped names can repeat across separate cards on a page.
    scopes: HashMap<NodeId, String>,
    targets: Vec<Target>,
}
struct Target {
    key: NodeId,
    default_name: String,
    expressions: Vec<(&'static str, String)>,
}

fn names(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| s.starts_with("--"))
}

impl Anchors {
    pub(crate) fn collect(doc: &BaseDocument) -> Self {
        let mut result = Self::default();
        let mut todo = vec![doc.root_element().id];
        while let Some(key) = todo.pop() {
            let Some(n) = doc.get_node(key) else { continue };
            todo.extend(n.children.iter().rev().copied());
            if !n.is_element() || n.primary_styles().is_none() {
                continue;
            }
            let scope = n.raw_computed("anchor-scope");
            if !scope.is_empty() && scope != "none" {
                result.scopes.insert(key, scope);
            }
            if !n.has_boxes() {
                continue;
            }
            for name in names(&n.raw_computed("anchor-name")) {
                result.names.entry(name.to_owned()).or_default().push(key);
            }
            result.order.insert(key, result.order.len());
            if !n.is_out_of_flow_box() {
                continue;
            }
            let expressions = PROPS
                .iter()
                .filter_map(|&prop| {
                    let value = n.raw_computed(prop);
                    (value.contains("anchor(") || value.contains("anchor-size("))
                        .then_some((prop, value))
                })
                .collect::<Vec<_>>();
            if !expressions.is_empty() {
                result.targets.push(Target {
                    key,
                    default_name: n.raw_computed("position-anchor"),
                    expressions,
                });
            }
        }
        result
    }

    fn scope(&self, doc: &BaseDocument, key: NodeId, name: &str) -> Option<NodeId> {
        if self.scopes.is_empty() {
            return None;
        }
        let mut next = Some(key);
        while let Some(id) = next {
            if let Some(value) = self.scopes.get(&id)
                && (value == "all" || names(value).any(|v| v == name))
            {
                return Some(id);
            }
            next = doc.get_node(id)?.parent;
        }
        None
    }
    fn find(&self, doc: &BaseDocument, target: NodeId, name: &str) -> Option<NodeId> {
        let candidates = self.names.get(name)?;
        let scope = self.scope(doc, target, name);
        // In-flow boxes have already been laid out. Out-of-flow dependencies
        // must precede the target to avoid cyclic positioning.
        candidates.iter().rev().copied().find(|&candidate| {
            if candidate == target || self.scope(doc, candidate, name) != scope {
                return false;
            }
            let mut next = Some(candidate);
            while let Some(id) = next {
                if id == target {
                    return false;
                }
                let Some(n) = doc.get_node(id) else {
                    return false;
                };
                if n.is_out_of_flow_box() && self.order.get(&id) >= self.order.get(&target) {
                    return false;
                }
                next = n.parent;
            }
            true
        })
    }

    pub(crate) fn edits(&self, doc: &BaseDocument) -> Vec<(NodeId, &'static str, String)> {
        let mut changes = vec![];
        for t in &self.targets {
            let Some(n) = doc.get_node(t.key) else {
                continue;
            };
            let parent = n.containing_block().and_then(|id| doc.get_node(id));
            let (vw, vh) = doc.viewport().logical_size();
            let scroll = doc.viewport_scroll();
            let mut block = Rect {
                x: if n.is_fixed_box() { 0. } else { -scroll.x },
                y: if n.is_fixed_box() { 0. } else { -scroll.y },
                width: vw.into(),
                height: vh.into(),
            };
            let mut to_local = kurbo::Affine::IDENTITY;
            if let Some(p) = parent
                && p.is_element()
                && !(p.is_root_element() && p.raw_computed("position") == "static")
                && let Some(r) = doc.get_client_bounding_rect(p.id)
            {
                block = Rect::from(r).inset(p.unrounded_layout().border.into());
                to_local = geometry::transform(doc, p).inverse();
            }
            let parent_rtl = parent.is_some_and(|p| p.raw_computed("direction") == "rtl");
            let own_rtl = n.raw_computed("direction") == "rtl";
            for &(prop, ref expr) in &t.expressions {
                let value = substitute(expr, |sizing, args| {
                    let (head, alternative) = args
                        .split_once(',')
                        .map_or((args, None), |(a, b)| (a, Some(b.trim())));
                    let mut name = t.default_name.as_str();
                    let mut side = "";
                    for word in head.split_ascii_whitespace() {
                        if word.starts_with("--") {
                            name = word
                        } else {
                            side = word
                        }
                    }
                    let resolve = || {
                        let key = self.find(doc, t.key, name)?;
                        let source = doc.get_node(key)?;
                        let rect = Rect::from(doc.get_client_bounding_rect(key)?)
                            .transformed(to_local * geometry::transform(doc, source));
                        let horizontal = prop.ends_with("width")
                            || prop.ends_with("left")
                            || prop.ends_with("right");
                        let result = if sizing {
                            let vertical = |id: NodeId| {
                                doc.get_node(id).is_some_and(|s| {
                                    s.raw_computed("writing-mode") != "horizontal-tb"
                                })
                            };
                            let use_width = match side {
                                "width" => true,
                                "height" => false,
                                "inline" => !vertical(key),
                                "block" => vertical(key),
                                "self-inline" => !vertical(t.key),
                                "self-block" => vertical(t.key),
                                "" => horizontal,
                                _ => return None,
                            };
                            if use_width { rect.width } else { rect.height }
                        } else {
                            let fraction = match side {
                                "left" if horizontal => 0.,
                                "right" if horizontal => 1.,
                                "top" if !horizontal => 0.,
                                "bottom" if !horizontal => 1.,
                                "center" => 0.5,
                                "inside" => f64::from(matches!(prop, "bottom" | "right")),
                                "outside" => f64::from(matches!(prop, "top" | "left")),
                                "start" | "end" => {
                                    f64::from((side == "end") ^ (horizontal && parent_rtl))
                                }
                                "self-start" | "self-end" => {
                                    f64::from((side == "self-end") ^ (horizontal && own_rtl))
                                }
                                other => {
                                    let ratio =
                                        other.strip_suffix('%')?.parse::<f64>().ok()? / 100.;
                                    if horizontal && parent_rtl {
                                        1. - ratio
                                    } else {
                                        ratio
                                    }
                                }
                            };
                            let x = rect.x + fraction * rect.width;
                            let y = rect.y + fraction * rect.height;
                            match prop {
                                "left" => x - block.x,
                                "right" => block.right() - x,
                                "top" => y - block.y,
                                "bottom" => block.bottom() - y,
                                _ => return None,
                            }
                        };
                        result.is_finite().then(|| format!("{result:.6}px"))
                    };
                    resolve().or_else(|| alternative.map(str::to_owned))
                });
                if let Some(v) = value
                    && doc.css_declaration_is_valid(prop, &v)
                {
                    changes.push((t.key, prop, v));
                }
            }
        }
        changes
    }
}

// Handle multiple anchor references inside the same calc/min/max expression.
// Work only on the normalized, parsed CSS supplied by Stylo.
fn substitute(expr: &str, mut replace: impl FnMut(bool, &str) -> Option<String>) -> Option<String> {
    let mut rest = expr;
    let mut out = String::new();
    while let Some(at) = rest.find("anchor") {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let (size, part) = if let Some(v) = tail.strip_prefix("anchor(") {
            (false, v)
        } else {
            (true, tail.strip_prefix("anchor-size(")?)
        };
        let mut depth = 1;
        let end = part.char_indices().find_map(|(pos, c)| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(pos)
        })?;
        out.push_str(&replace(size, &part[..end])?);
        rest = &part[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}
