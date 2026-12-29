//! A geometry debugger. The SVG contains only fixed markup, escaped text and
//! measurements. It never embeds input attributes as SVG markup.
use crate::Snapshot;
use std::fmt::Write;

fn xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(' '),
            '\u{fffe}' | '\u{ffff}' | '\0'..='\u{1f}' => out.push('�'),
            _ => out.push(c),
        }
    }
    out
}
impl Snapshot {
    /// Export the current viewport at one SVG unit per CSS pixel. Titles
    /// expose box identifiers and dimensions in an interactive SVG viewer.
    pub fn diagram(&self) -> String {
        let w = self.view.width;
        let h = self.view.height;
        let width = w.max(340) + 56;
        let height = h + 152;
        let left = (width - w) / 2;
        let right = width - 28;
        let footer = h + 124;
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" font-family="Liberation Sans,Arial,sans-serif">
<title>Layout inspection, {w} by {h} CSS pixels</title>
<defs><clipPath id="port"><rect width="{w}" height="{h}"/></clipPath>
<pattern id="dots" width="16" height="16" patternUnits="userSpaceOnUse"><circle cx="1" cy="1" r=".8" fill="#304050"/></pattern></defs>
<rect width="100%" height="100%" fill="#0c1522"/>
<g transform="translate(28 24)" fill="none" stroke-width="2"><rect width="26" height="26" rx="3" stroke="#7ce4c7"/><path d="M0 9H26M10 9V26" stroke="#7ce4c7"/></g>
<text x="66" y="43" font-size="18" font-weight="bold" fill="#f0f7ff">Layout map</text>
<text x="{right}" y="42" text-anchor="end" font-size="13" font-family="Liberation Mono,monospace" fill="#a6bbcf">{w} × {h} px</text>
<g transform="translate({left} 72)">
<rect width="{w}" height="{h}" fill="#101e2d" stroke="#3a5065"/>
<rect width="{w}" height="{h}" fill="url(#dots)"/>
<g clip-path="url(#port)">"##
        );
        for b in &self.boxes {
            if b.anonymous || matches!(b.tag.as_str(), "html" | "body") || b.visibility == "hidden"
            {
                continue;
            }
            let r = b.visual;
            if r.width <= 0.
                || r.height <= 0.
                || r.right() < 0.
                || r.bottom() < 0.
                || r.x > w as f64
                || r.y > h as f64
            {
                continue;
            }
            let color = if b.display.contains("grid") {
                "#ffbf70"
            } else if b.display.contains("flex") {
                "#62e3bf"
            } else {
                "#85aefa"
            };
            let alpha = if b.id.is_some() { 0.78 } else { 0.26 };
            let id =
                b.id.as_ref()
                    .map(|s| format!("#{}", xml(s)))
                    .unwrap_or_default();
            writeln!(out,r#"<rect x="{:.3}" y="{:.3}" width="{:.3}" height="{:.3}" fill="{color}" fill-opacity=".032" stroke="{color}" stroke-opacity="{alpha}"><title>{}{id} · {} · {:.1} × {:.1} at {:.1}, {:.1}</title></rect>"#,r.x,r.y,r.width,r.height,xml(&b.tag),xml(&b.display),r.width,r.height,r.x,r.y).unwrap();
        }
        for b in &self.boxes {
            if b.lines.is_empty() || b.visibility == "hidden" {
                continue;
            }
            let [a, c, d, e, f, g] = b.transform;
            writeln!(out, r#"<g transform="matrix({a} {c} {d} {e} {f} {g})">"#).unwrap();
            for l in &b.lines {
                let r = l.bounds;
                let base = l.baseline;
                let text = xml(l.text.trim_end());
                if text.is_empty() {
                    continue;
                }
                if b.writing_mode.starts_with("vertical") || b.writing_mode.starts_with("sideways")
                {
                    writeln!(out,r##"<path d="M{base} {}v{}" stroke="#e69bd6"><title>{text}</title></path>"##,r.y,r.height).unwrap();
                    continue;
                }
                if r.width <= 0. {
                    continue;
                }
                let size = l
                    .runs
                    .first()
                    .map_or(14., |run| run.font_size)
                    .clamp(1., 512.);
                let rtl = b.direction == "rtl";
                let direction = if rtl { "rtl" } else { "ltr" };
                let start = if rtl { r.right() } else { r.x };
                writeln!(out,r##"<path d="M{} {base}h{}" stroke="#e69bd6" stroke-opacity=".64" stroke-dasharray="3 3"/><text x="{start}" y="{base}" direction="{direction}" fill="#f5f9ff" font-size="{size}" textLength="{}" lengthAdjust="spacingAndGlyphs">{text}</text>"##,r.x,r.width,r.width).unwrap();
            }
            out.push_str("</g>");
        }
        out.push_str("</g></g>");
        for (x, c, label) in [
            (28, "#85aefa", "Box"),
            (97, "#62e3bf", "Flex"),
            (175, "#ffbf70", "Grid"),
            (250, "#e69bd6", "Baseline"),
        ] {
            writeln!(out,r#"<g transform="translate({x} {footer})"><circle r="4" cx="5" cy="-4" fill="{c}"/><text x="18" font-size="13" fill="{c}">{label}</text></g>"#).unwrap();
        }
        if width > 650 {
            writeln!(out,r##"<text x="{right}" y="{footer}" text-anchor="end" font-size="13" fill="#b5c8dc">{} boxes  /  {} lines</text>"##,self.boxes.len(),self.boxes.iter().map(|b|b.lines.len()).sum::<usize>()).unwrap();
        }
        out.push_str("</svg>\n");
        out
    }
}
