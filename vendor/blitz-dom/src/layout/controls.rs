//! Intrinsic content-box metrics for horizontal, single-line form controls.
//! The normal leaf layout algorithm still applies CSS dimensions and edges.
use super::{BaseDocument, DomNodeId};
use crate::text::parley::{document::face_widths, stylo_to_parley};
use markup5ever::local_name;

pub(super) fn intrinsic(doc: &mut BaseDocument, id: DomNodeId) -> Option<taffy::Size<f32>> {
    let node = &doc.nodes[id];
    let el = node.element_data()?;
    let tag = el.name.local.as_ref();
    if !matches!(tag, "input" | "select") {
        return None;
    }
    let columns = el
        .attr(local_name!("size"))
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|n| *n > 0);
    if tag == "input" {
        let kind = el.attr(local_name!("type")).unwrap_or("text");
        if !["text", "email", "password", "tel", "url", "search"]
            .iter()
            .any(|k| kind.eq_ignore_ascii_case(k))
        {
            return None;
        }
    } else if columns.is_some_and(|n| n > 1) || el.attr(local_name!("multiple")).is_some() {
        return None;
    }
    let style = node.primary_styles()?;
    let mut fonts = doc.font_ctx.lock().unwrap();
    let face = face_widths(&mut fonts, &style);
    if tag == "input" {
        // Reserve one character slot for the widest glyph on the face.
        let count = columns.unwrap_or(20).min(524288);
        let width = (face.maximum + (count - 1) as f32 * face.average).ceil();
        return Some(taffy::Size {
            width,
            height: face.line,
        });
    }
    // A closed dropdown reserves space for the widest label even when a
    // shorter option is selected. Include optgroups, skip hidden choices.
    let mut stack = node.children.clone();
    let mut width = 0.0_f32;
    let text_style = stylo_to_parley::style(id, &style);
    while let Some(key) = stack.pop() {
        let option = &doc.nodes[key];
        let Some(data) = option.element_data() else {
            continue;
        };
        if data.attr(local_name!("hidden")).is_some() {
            continue;
        }
        if data.name.local == local_name!("optgroup") {
            stack.extend_from_slice(&option.children);
        } else if data.name.local != local_name!("option") {
            continue;
        }
        let raw = data
            .attr(local_name!("label"))
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| option.text_content());
        let label = raw.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
        if label.is_empty() {
            continue;
        }
        let mut builder = doc
            .layout_ctx
            .tree_builder(&mut fonts, 1.0, true, &text_style);
        // Native menu sizing measures words independently, without pair
        // kerning from the preceding word into a separator.
        for (i, word) in label.split(' ').enumerate() {
            if i > 0 {
                builder.push_shaping_split();
                builder.push_text(" ");
                builder.push_shaping_split();
            }
            builder.push_text(word);
        }
        let (layout, _) = builder.build();
        width = width.max(layout.calculate_content_widths().max);
    }
    // The UA supplies the arrow area as inline padding and the border separately.
    Some(taffy::Size {
        width: width.ceil(),
        height: face.line + 2.0,
    })
}
