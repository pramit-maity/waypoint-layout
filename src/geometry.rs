use super::{Error, Page, Result, View, identifier};
use blitz_dom::{BaseDocument, BoundingRect, Node, NodeId};
use kurbo::Affine;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
impl From<BoundingRect> for Rect {
    fn from(r: BoundingRect) -> Self {
        Self {
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
        }
    }
}
impl Rect {
    pub fn right(self) -> f64 {
        self.x + self.width
    }
    pub fn bottom(self) -> f64 {
        self.y + self.height
    }
    pub(crate) fn inset(self, e: Edges) -> Self {
        Self {
            x: self.x + e.left,
            y: self.y + e.top,
            width: (self.width - e.left - e.right).max(0.),
            height: (self.height - e.top - e.bottom).max(0.),
        }
    }
    pub(crate) fn transformed(self, m: Affine) -> Self {
        let b = m.transform_rect_bbox(kurbo::Rect::new(
            self.x,
            self.y,
            self.right(),
            self.bottom(),
        ));
        Self {
            x: b.x0,
            y: b.y0,
            width: b.width(),
            height: b.height(),
        }
    }
    fn finite(self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|x| x.is_finite())
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Edges {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}
impl From<taffy::Rect<f32>> for Edges {
    fn from(e: taffy::Rect<f32>) -> Self {
        Self {
            top: e.top.into(),
            right: e.right.into(),
            bottom: e.bottom.into(),
            left: e.left.into(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Run {
    pub bytes: [usize; 2],
    pub rtl: bool,
    pub font_size: f32,
    pub advance: f32,
    pub glyph_count: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Line {
    pub text: String,
    pub bytes: [usize; 2],
    pub bounds: Rect,
    /// The baseline is a viewport y coordinate for horizontal text, x for vertical.
    pub baseline: f64,
    pub runs: Vec<Run>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LayoutBox {
    pub key: u64,
    pub parent: Option<u64>,
    pub layout_parent: Option<u64>,
    pub id: Option<String>,
    pub tag: String,
    pub anonymous: bool,
    pub display: String,
    pub position: String,
    pub writing_mode: String,
    pub direction: String,
    pub visibility: String,
    pub z_index: i32,
    pub order: i32,
    pub border_box: Rect,
    pub padding_box: Rect,
    pub content_box: Rect,
    pub margin: Edges,
    pub border: Edges,
    pub padding: Edges,
    pub visual: Rect,
    pub transform: [f64; 6],
    pub scroll_size: [f32; 2],
    pub overflow: [String; 2],
    pub fragments: Vec<Rect>,
    pub lines: Vec<Line>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hit {
    pub key: u64,
    pub id: Option<String>,
    pub text_position: Option<(u64, usize)>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub generation: u64,
    pub view: View,
    pub actual_scroll: [f64; 2],
    pub document_size: [f64; 2],
    pub boxes: Vec<LayoutBox>,
    pub warnings: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChangeSet {
    pub added: Vec<u64>,
    pub changed: Vec<u64>,
    pub removed: Vec<u64>,
}
impl Snapshot {
    pub fn by_id(&self, id: &str) -> Option<&LayoutBox> {
        self.boxes.iter().find(|b| b.id.as_deref() == Some(id))
    }
    pub fn by_key(&self, key: u64) -> Option<&LayoutBox> {
        self.boxes.iter().find(|b| b.key == key)
    }
    /// Compare snapshots of the same live Page. Keys are local to one document.
    pub fn changes_since(&self, old: &Self) -> ChangeSet {
        let mut prior: BTreeMap<_, _> = old.boxes.iter().map(|b| (b.key, b)).collect();
        let mut diff = ChangeSet {
            added: vec![],
            changed: vec![],
            removed: vec![],
        };
        for b in &self.boxes {
            match prior.remove(&b.key) {
                Some(prev) if prev != b => diff.changed.push(b.key),
                None => diff.added.push(b.key),
                _ => {}
            }
        }
        diff.removed.extend(prior.into_keys());
        diff
    }
}
pub(crate) fn transform(doc: &BaseDocument, n: &Node) -> Affine {
    let mut world = Affine::IDENTITY;
    let mut at = Some(n);
    for _ in 0..=super::MAX_DEPTH {
        let Some(node) = at else { break };
        if let Some(t) = node.transform().as_deref()
            && let Some(r) = doc.get_client_bounding_rect(node.id)
        {
            world = Affine::translate((r.x, r.y)) * *t * Affine::translate((-r.x, -r.y)) * world;
        }
        at = node.layout_parent.get().and_then(|id| doc.get_node(id));
    }
    world
}
fn line_boxes(n: &Node, content: Rect, mode: &str) -> Vec<Line> {
    let Some(t) = n.element_data().and_then(|e| e.inline_layout_data.as_ref()) else {
        return vec![];
    };
    let scale = f64::from(t.layout.scale());
    // Preformatted hanging spaces still own selectable, visible fragments.
    let preserve = matches!(
        n.raw_computed("white-space-collapse").as_str(),
        "preserve" | "break-spaces"
    );
    let vertical = mode.starts_with("vertical") || mode.starts_with("sideways");
    let reverse = mode.ends_with("-rl");
    let start = if vertical { content.y } else { content.x };
    let block = |coord: f32| {
        let d = f64::from(t.block_offset) + f64::from(coord) / scale;
        if !vertical {
            content.y + d
        } else if reverse {
            content.right() - d
        } else {
            content.x + d
        }
    };
    t.layout
        .lines()
        .map(|line| {
            let m = line.metrics();
            let a = block(m.block_min_coord);
            let b = block(m.block_max_coord);
            // A trailing collapsed space hangs on the left for right-to-left lines.
            let hanging = if t.layout.is_rtl() && !preserve {
                m.hanging_advance
            } else {
                0.
            };
            let inline = start + f64::from(m.inline_min_coord + m.offset + hanging) / scale;
            let advance =
                f64::from((m.advance - if preserve { 0. } else { m.hanging_advance }).max(0.))
                    / scale;
            let bounds = if vertical {
                Rect {
                    x: a.min(b),
                    y: inline,
                    width: (b - a).abs(),
                    height: advance,
                }
            } else {
                Rect {
                    x: inline,
                    y: a,
                    width: advance,
                    height: (b - a).abs(),
                }
            };
            let range = line.text_range();
            let runs = line
                .runs()
                .map(|run| {
                    let r = run.text_range();
                    Run {
                        bytes: [r.start, r.end],
                        rtl: run.is_rtl(),
                        font_size: run.font_size() / scale as f32,
                        advance: run.advance() / scale as f32,
                        glyph_count: run.clusters().map(|c| c.glyphs().count()).sum(),
                    }
                })
                .collect();
            Line {
                text: t.text.get(range.clone()).unwrap_or_default().into(),
                bytes: [range.start, range.end],
                bounds,
                baseline: block(m.baseline),
                runs,
            }
        })
        .collect()
}
fn parent(doc: &BaseDocument, n: &Node) -> Option<NodeId> {
    n.parent
        .and_then(|key| doc.get_node(key))
        .filter(|p| p.element_data().is_some())
        .map(|p| p.id)
}
pub(super) fn capture(page: &Page) -> Result<Snapshot> {
    let doc = &page.doc;
    let mut boxes = Vec::new();
    let mut total = 0;
    let scroll = doc.viewport_scroll();
    let mut size = [page.view.width as f64, page.view.height as f64];
    for (key, n) in doc.tree().iter() {
        let Some(e) = n.element_data() else { continue };
        if !n.is_anonymous() && (!n.has_boxes() || n.primary_styles().is_none()) {
            continue;
        }
        if n.is_anonymous() && n.try_layout_data().is_none() {
            continue;
        }
        let Some(r) = doc.get_client_bounding_rect(key) else {
            continue;
        };
        let border_box = Rect::from(r);
        let m = transform(doc, n);
        let visual = border_box.transformed(m);
        if !visual.finite() {
            return Err(Error::Limit("invalid layout geometry"));
        }
        let style = |p: &str| doc.resolved_style_value(key, p);
        let wm = style("writing-mode");
        let l = n.unrounded_layout();
        let padding = Edges::from(l.padding);
        let border = Edges::from(l.border);
        let padding_box = border_box.inset(border);
        let content_box = padding_box.inset(padding);
        let fragments = doc
            .node_client_rects(key)
            .into_iter()
            .map(Rect::from)
            .collect::<Vec<_>>();
        let lines = line_boxes(n, content_box, &wm);
        total += lines.len() + fragments.len();
        if total > 250_000 {
            return Err(Error::Limit("line or box fragments"));
        }
        let scroll_size = [n.scroll_width(), n.scroll_height()];
        if n.is_root_element() {
            size[0] = size[0].max(f64::from(scroll_size[0])).max(border_box.width);
            size[1] = size[1]
                .max(f64::from(scroll_size[1]))
                .max(border_box.height);
        }
        boxes.push(LayoutBox {
            key: key.as_u64(),
            parent: parent(doc, n).map(NodeId::as_u64),
            layout_parent: n.layout_parent.get().map(NodeId::as_u64),
            id: identifier(n),
            tag: e.name.local.to_string(),
            anonymous: n.is_anonymous(),
            display: style("display"),
            position: style("position"),
            writing_mode: wm,
            direction: style("direction"),
            visibility: style("visibility"),
            z_index: n.z_index(),
            order: n.order(),
            margin: l.margin.into(),
            border,
            padding,
            border_box,
            padding_box,
            content_box,
            visual,
            transform: m.as_coeffs(),
            scroll_size,
            overflow: [style("overflow-x"), style("overflow-y")],
            fragments,
            lines,
        })
    }
    Ok(Snapshot {
        generation: page.generation,
        view: page.view,
        actual_scroll: [scroll.x, scroll.y],
        document_size: size,
        boxes,
        warnings: page.warnings.clone(),
    })
}
