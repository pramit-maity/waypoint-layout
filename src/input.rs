use super::{Error, MAX_DEPTH, MAX_INPUT, MAX_NODES, Result, View, bad};
use blitz_dom::{Attribute, BaseDocument, DocumentMutator, NodeId, QualName, ns};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MediaSize {
    pub width: u32,
    pub height: u32,
}
impl MediaSize {
    pub(super) fn validate(self) -> Result<()> {
        if !(1..=1_000_000).contains(&self.width) || !(1..=1_000_000).contains(&self.height) {
            return Err(bad("invalid image dimensions"));
        }
        Ok(())
    }
}
/// Direct adapter for independent DOM and style components. A missing tag
/// represents a text leaf. Element text precedes children.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyledNode {
    pub tag: Option<String>,
    pub id: Option<String>,
    pub attributes: BTreeMap<String, String>,
    pub style: BTreeMap<String, String>,
    pub text: String,
    pub children: Vec<StyledNode>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Request {
    pub view: View,
    pub html: Option<String>,
    pub tree: Option<StyledNode>,
    pub css: String,
    pub images: BTreeMap<String, MediaSize>,
    /// Lay out HTML fallback children instead of the canvas bitmap.
    pub canvas_fallback: bool,
}
impl Request {
    pub(super) fn validate(&self) -> Result<()> {
        if self.html.is_some() == self.tree.is_some() {
            return Err(bad("supply exactly one of html or tree"));
        }
        let mut bytes = self.css.len() + self.html.as_ref().map_or(0, String::len);
        let mut nodes = 0;
        if let Some(tree) = &self.tree {
            let mut stack = vec![(tree, 0)];
            while let Some((n, depth)) = stack.pop() {
                nodes += 1;
                if depth > MAX_DEPTH - 4 || nodes > MAX_NODES {
                    return Err(Error::Limit("styled tree dimensions"));
                }
                if let Some(tag) = n.tag.as_deref() {
                    if tag.is_empty()
                        || !tag.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
                        || matches!(tag, "html" | "body" | "head" | "script" | "style")
                    {
                        return Err(bad("tree root and children must be HTML body elements"));
                    }
                    bytes += tag.len();
                } else if n.id.is_some()
                    || !n.children.is_empty()
                    || !n.attributes.is_empty()
                    || !n.style.is_empty()
                {
                    return Err(bad("text leaf cannot carry attributes or children"));
                }
                if n.attributes.contains_key("id") && n.id.is_some()
                    || n.attributes.contains_key("style") && !n.style.is_empty()
                {
                    return Err(bad("duplicate id or style field"));
                }
                for (k, v) in n.style.iter().chain(&n.attributes) {
                    bytes += k.len() + v.len();
                }
                bytes += n.text.len() + n.id.as_ref().map_or(0, String::len);
                stack.extend(n.children.iter().map(|c| (c, depth + 1)));
            }
        }
        if bytes > MAX_INPUT || self.images.len() > MAX_NODES {
            return Err(Error::Limit("request size"));
        }
        Ok(())
    }
}
fn elem(name: &str) -> QualName {
    QualName::new(None, ns!(html), name.into())
}
fn attr(name: &str, value: &str) -> Attribute {
    Attribute {
        name: QualName::new(None, ns!(), name.into()),
        value: value.to_owned(),
    }
}
fn build(m: &mut DocumentMutator<'_>, n: &StyledNode) -> NodeId {
    let Some(tag) = &n.tag else {
        return m.create_text_node(&n.text);
    };
    let mut attrs = n
        .attributes
        .iter()
        .map(|(k, v)| attr(k, v))
        .collect::<Vec<_>>();
    if let Some(id) = &n.id {
        attrs.push(attr("id", id))
    }
    if !n.style.is_empty() {
        let mut style = String::new();
        for (k, v) in &n.style {
            style.push_str(k);
            style.push(':');
            style.push_str(v);
            style.push(';');
        }
        attrs.push(attr("style", &style))
    }
    let el = m.create_element(elem(tag), attrs);
    let mut children = Vec::new();
    if !n.text.is_empty() {
        children.push(m.create_text_node(&n.text))
    }
    for child in &n.children {
        children.push(build(m, child))
    }
    if !children.is_empty() {
        m.append_children(el, &children)
    }
    el
}
pub(super) fn populate(doc: &mut BaseDocument, request: &Request) -> Result<()> {
    if !request.css.is_empty() {
        let head = doc
            .find_head_node()
            .ok_or_else(|| bad("missing document head"))?
            .id;
        let mut m = doc.mutate();
        let sheet = m.create_element(elem("style"), vec![]);
        let text = m.create_text_node(&request.css);
        m.append_children(sheet, &[text]);
        m.append_children(head, &[sheet]);
    }
    if let Some(tree) = &request.tree {
        let body = doc
            .find_body_node()
            .ok_or_else(|| bad("missing document body"))?
            .id;
        let mut m = doc.mutate();
        let child = build(&mut m, tree);
        m.append_children(body, &[child]);
    }
    Ok(())
}
