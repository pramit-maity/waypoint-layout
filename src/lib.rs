//! Standalone HTML and styled-tree layout. All coordinates are in CSS pixels.
#![forbid(unsafe_code)]
mod anchors;
mod diagram;
mod fonts;
mod geometry;
mod input;
mod passes;
use blitz_dom::{BaseDocument, DocumentConfig, MediaType, Node, NodeId};
use blitz_html::HtmlDocument;
use blitz_traits::{
    shell::{ColorScheme, Viewport},
    time::Timestamp,
};
pub use geometry::{ChangeSet, Edges, Hit, LayoutBox, Line, Rect, Run, Snapshot};
pub use input::{MediaSize, Request, StyledNode};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const MAX_INPUT: usize = 4 * 1024 * 1024;
const MAX_NODES: usize = 50_000;
const MAX_DEPTH: usize = 256;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid request ({0})")]
    Invalid(String),
    #[error("layout limit exceeded ({0})")]
    Limit(&'static str),
    #[error("no matching element for {0}")]
    Missing(String),
    #[error("layout dependency failed while processing this input")]
    Backend,
}
pub type Result<T> = std::result::Result<T, Error>;
fn bad(s: impl Into<String>) -> Error {
    Error::Invalid(s.into())
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct View {
    pub width: u32,
    pub height: u32,
    pub dark: bool,
    pub print: bool,
    pub scroll_x: f64,
    pub scroll_y: f64,
    pub time_ms: u32,
}
impl Default for View {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            dark: false,
            print: false,
            scroll_x: 0.,
            scroll_y: 0.,
            time_ms: 0,
        }
    }
}
impl View {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            ..Self::default()
        }
    }
    fn viewport(self) -> Result<Viewport> {
        if !(1..=32768).contains(&self.width) || !(1..=32768).contains(&self.height) {
            return Err(Error::Limit(
                "viewport must be 1 to 32768 CSS pixels per axis",
            ));
        }
        if !self.scroll_x.is_finite() || !self.scroll_y.is_finite() {
            return Err(bad("scroll offsets must be finite"));
        }
        Ok(Viewport::new(
            self.width,
            self.height,
            1.,
            if self.dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            },
        ))
    }
}

/// Stateful interface. Create one session per document on a layout thread.
/// The host retains ownership of network requests, scripts, pixels and display.
pub struct Page {
    doc: BaseDocument,
    view: View,
    generation: u64,
    dirty: bool,
    warnings: Vec<String>,
    adjustments: passes::Adjustments,
}
fn guard<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(Err(Error::Backend))
}

impl Page {
    pub fn from_html(html: &str, view: View) -> Result<Self> {
        Self::new(&Request {
            html: Some(html.into()),
            view,
            ..Default::default()
        })
    }
    pub fn new(request: &Request) -> Result<Self> {
        request.validate()?;
        let view = request.view;
        let config = DocumentConfig {
            viewport: Some(view.viewport()?),
            media_type: Some(if view.print {
                MediaType::print()
            } else {
                MediaType::screen()
            }),
            font_ctx: Some(fonts::context()),
            incremental: Some(true),
            ..Default::default()
        };
        guard(|| {
            let mut doc = HtmlDocument::from_html(
                request
                    .html
                    .as_deref()
                    .unwrap_or("<!doctype html><html><head></head><body></body></html>"),
                config,
            )
            .into_inner();
            input::populate(&mut doc, request)?;
            if request.canvas_fallback {
                let ids: Vec<_> = doc
                    .tree()
                    .iter()
                    .filter_map(|(id, n)| {
                        (n.element_data()?.name.local == blitz_dom::local_name!("canvas"))
                            .then_some(id)
                    })
                    .collect();
                for id in ids {
                    if let Some(el) = doc.get_node_mut(id).and_then(|n| n.element_data_mut()) {
                        el.canvas_fallback = true;
                    }
                }
            }
            let mut page = Self {
                doc,
                view,
                generation: 0,
                dirty: true,
                warnings: Vec::new(),
                adjustments: Default::default(),
            };
            page.check_tree()?;
            for (id, size) in &request.images {
                page.set_image_size(id, *size)?;
            }
            page.scan_resources();
            Ok(page)
        })
    }
    fn check_tree(&self) -> Result<()> {
        if self.doc.tree().len() > MAX_NODES {
            return Err(Error::Limit("50000 document nodes"));
        }
        let mut todo = vec![(self.doc.root_node().id, 0)];
        while let Some((id, depth)) = todo.pop() {
            if depth > MAX_DEPTH {
                return Err(Error::Limit("256 nested elements"));
            }
            if let Some(n) = self.doc.get_node(id) {
                todo.extend(n.children.iter().map(|&child| (child, depth + 1)));
            }
        }
        Ok(())
    }
    fn scan_resources(&mut self) {
        let mut flags = [false; 5];
        for (_, node) in self.doc.tree().iter() {
            let Some(el) = node.element_data() else {
                continue;
            };
            match el.name.local.as_ref() {
                "script" => flags[0] = true,
                "link"
                    if el
                        .attr(blitz_dom::local_name!("rel"))
                        .is_some_and(|r| r.contains("stylesheet")) =>
                {
                    flags[1] = true
                }
                "img" if el.raster_image_data().is_none() => flags[2] = true,
                "iframe" | "video" | "object" => flags[3] = true,
                "input" | "textarea" | "select" | "button" => flags[4] = true,
                _ => {}
            }
        }
        let messages = [
            "Scripts are inert. Supply the post-script tree if needed.",
            "Linked CSS is offline. Supply it with the request.",
            "An image has no supplied intrinsic size. Only HTML or CSS sizing is available.",
            "Embedded media is represented by its outer box.",
            "Native control sizes are approximate. Explicit CSS sizes are more predictable.",
        ];
        self.warnings = messages
            .into_iter()
            .zip(flags)
            .filter(|(_, on)| *on)
            .map(|(s, _)| s.into())
            .collect();
    }
    fn lookup(&self, id: &str) -> Result<NodeId> {
        self.doc
            .get_element_by_id(id)
            .ok_or_else(|| Error::Missing(format!("#{id}")))
    }
    pub fn set_view(&mut self, view: View) -> Result<()> {
        if self.view.print != view.print {
            return Err(bad("start a new document to change media type"));
        }
        let viewport = view.viewport()?;
        if view.time_ms < self.view.time_ms {
            return Err(bad("time cannot decrease on a live document"));
        }
        if self.doc.get_viewport() != viewport {
            self.doc.set_viewport(viewport)
        }
        self.view = view;
        self.dirty = true;
        Ok(())
    }
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        self.set_view(View {
            width,
            height,
            ..self.view
        })
    }
    pub fn view(&self) -> View {
        self.view
    }
    /// Set an inline CSS property by element id. None removes the declaration.
    pub fn set_property(&mut self, id: &str, name: &str, value: Option<&str>) -> Result<()> {
        if name.is_empty() || name.len() > 512 || value.is_some_and(|s| s.len() > MAX_INPUT) {
            return Err(bad("style property size"));
        }
        let key = self.lookup(id)?;
        if let Some(v) = value {
            if !self.doc.css_declaration_is_valid(name, v) {
                return Err(bad(format!("unsupported declaration {name}")));
            }
            self.adjustments.reset(&mut self.doc);
            self.doc.set_style_property(key, name, v);
        } else {
            self.adjustments.reset(&mut self.doc);
            self.doc.remove_style_property(key, name);
        }
        self.dirty = true;
        Ok(())
    }
    pub fn set_text(&mut self, id: &str, text: &str) -> Result<()> {
        if text.len() > MAX_INPUT {
            return Err(Error::Limit("text bytes"));
        }
        let key = self.lookup(id)?;
        let mut m = self.doc.mutate();
        let child = m.create_text_node(text);
        m.replace_children(key, &[child]);
        self.dirty = true;
        Ok(())
    }
    /// The external image decoder supplies dimensions. No pixel buffer is allocated.
    pub fn set_image_size(&mut self, id: &str, size: MediaSize) -> Result<()> {
        use blitz_dom::node::{ImageData, RasterImageData, SpecialElementData};
        size.validate()?;
        let key = self.lookup(id)?;
        let node = self
            .doc
            .get_node_mut(key)
            .ok_or_else(|| bad("missing image"))?;
        let el = node
            .element_data_mut()
            .ok_or_else(|| bad("expected image element"))?;
        if el.name.local != blitz_dom::local_name!("img") {
            return Err(bad("intrinsic dimensions require an img"));
        }
        el.special_data = SpecialElementData::Image(Box::new(ImageData::Raster(
            RasterImageData::new(size.width, size.height, Default::default()),
        )));
        node.invalidate_layout_cache();
        node.mark_intrinsic_size_changed();
        self.dirty = true;
        self.scan_resources();
        Ok(())
    }
    fn resolve(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.check_tree()?;
        guard(|| {
            self.adjustments.reset(&mut self.doc);
            let time = Timestamp::from_duration(Duration::from_millis(self.view.time_ms.into()));
            if self.generation == 0 && self.view.time_ms > 0 {
                self.doc.resolve_at_time_origin();
            }
            self.doc.resolve_frame(time);
            self.adjustments
                .settle(&mut self.doc, time, &mut self.warnings);
            let old = self.doc.viewport_scroll();
            let dx = self.view.scroll_x - old.x;
            let dy = self.view.scroll_y - old.y;
            if dx != 0. || dy != 0. {
                // Blitz consumes wheel deltas. Our API exposes document offsets.
                self.doc.scroll_viewport_by(-dx, -dy);
                self.doc.resolve_frame(time);
            }
            self.adjustments
                .anchors(&mut self.doc, time, &mut self.warnings);
            self.adjustments.sticky(&mut self.doc);
            if self.doc.tree().len() > MAX_NODES * 2 {
                return Err(Error::Limit("generated boxes"));
            }
            self.generation += 1;
            self.dirty = false;
            Ok(())
        })
    }
    pub fn snapshot(&mut self) -> Result<Snapshot> {
        self.resolve()?;
        guard(|| geometry::capture(self))
    }
    pub fn hit_test(&mut self, x: f32, y: f32) -> Result<Option<Hit>> {
        self.resolve()?;
        if !x.is_finite() || !y.is_finite() {
            return Err(bad("non-finite hit coordinates"));
        }
        let Some(key) = self.doc.element_from_point(x, y) else {
            return Ok(None);
        };
        let n = self
            .doc
            .get_node(key)
            .ok_or_else(|| bad("missing hit node"))?;
        let text = self.doc.find_text_position(x, y);
        Ok(Some(Hit {
            key: key.as_u64(),
            id: identifier(n),
            text_position: text.map(|(id, byte)| (id.as_u64(), byte)),
        }))
    }
    pub fn query(&mut self, selector: &str) -> Result<Vec<u64>> {
        self.resolve()?;
        self.doc
            .query_selector_all(selector)
            .map(|v| v.iter().map(|x| x.as_u64()).collect())
            .map_err(|_| bad("invalid CSS selector"))
    }
    pub fn computed(&mut self, id: &str, property: &str) -> Result<String> {
        self.resolve()?;
        Ok(self.doc.resolved_style_value(self.lookup(id)?, property))
    }
}
fn identifier(n: &Node) -> Option<String> {
    n.element_data()?
        .attr(blitz_dom::local_name!("id"))
        .map(String::from)
}
pub fn layout(request: &Request) -> Result<Snapshot> {
    Page::new(request)?.snapshot()
}
pub fn layout_html(html: &str, width: u32, height: u32) -> Result<Snapshot> {
    Page::from_html(html, View::new(width, height))?.snapshot()
}
pub const DEMO: &str = include_str!("../examples/observatory.html");

/// Run the layout passes on a live document owned by the tab. Keep the
/// adjustments across frames so reset can remove the previous overrides.
#[derive(Default)]
pub struct DesktopLayout(passes::Adjustments);
impl DesktopLayout {
    pub fn resolve(&mut self, doc: &mut BaseDocument, time: Timestamp) {
        let mut warnings = Vec::new();
        self.0.reset(doc);
        doc.resolve_frame(time);
        self.0.settle(doc, time, &mut warnings);
        self.0.anchors(doc, time, &mut warnings);
        self.0.sticky(doc);
    }
}
