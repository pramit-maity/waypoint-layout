//! Re-run the cross-browser geometry checks with a local test Chromium.
#[path = "support/cases.rs"]
mod cases;
#[path = "support/chromium.rs"]
mod chromium;
#[path = "support/variations.rs"]
mod variations;
use browser_layout::{Page, Rect, View};
use chromium::{Chrome, TestResult};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufWriter, Write},
};

fn rect(v: &Value) -> Rect {
    let n = |i: usize| v[i].as_f64().expect("Chromium coordinate");
    Rect {
        x: n(0),
        y: n(1),
        width: n(2),
        height: n(3),
    }
}
fn reference(v: &Value) -> (BTreeMap<String, Option<Rect>>, Vec<Rect>) {
    let doc = &v["documents"][0];
    let nodes = &doc["nodes"];
    let l = &doc["layout"];
    let strings = |n: &Value| v["strings"][n.as_u64().unwrap() as usize].as_str().unwrap();
    let mut map = BTreeMap::new();
    for (i, attrs) in nodes["attributes"].as_array().unwrap().iter().enumerate() {
        if let Some(a) = attrs.as_array() {
            for p in a.as_chunks::<2>().0 {
                if strings(&p[0]) == "id" {
                    let b = l["nodeIndex"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .position(|n| n.as_u64() == Some(i as u64))
                        .map(|j| rect(&l["bounds"][j]));
                    map.insert(strings(&p[1]).to_owned(), b);
                }
            }
        }
    }
    let text = doc["textBoxes"]["bounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(rect)
        .collect();
    (map, text)
}
fn csv_rect(b: Option<Rect>) -> String {
    match b {
        Some(r) => format!("{:.4},{:.4},{:.4},{:.4}", r.x, r.y, r.width, r.height),
        None => ",,,".into(),
    }
}
fn delta(a: Rect, b: Rect) -> f64 {
    [
        (a.x - b.x).abs(),
        (a.y - b.y).abs(),
        (a.width - b.width).abs(),
        (a.height - b.height).abs(),
    ]
    .into_iter()
    .fold(0., f64::max)
}
fn main() -> TestResult<()> {
    let mut chrome = Chrome::open()?;
    let mut args = std::env::args().skip(1);
    let dest = args.next().ok_or("provide a new path for the CSV report")?;
    let mode = args.next().unwrap_or_else(|| "fresh".into());
    let mut out = BufWriter::new(File::create_new(dest)?);
    writeln!(
        out,
        "case,width,height,item,reference_x,reference_y,reference_width,reference_height,rust_x,rust_y,rust_width,rust_height,max_error,match"
    )?;
    let mut total = 0;
    let mut matches = 0;
    let mut tc = 0;
    let mut tm = 0;
    let cases = match args.next().as_deref() {
        Some("extended") => cases::extended(),
        Some("variations") => variations::variations(),
        None | Some("main") => cases::cases(),
        _ => return Err("expected main, extended or variations".into()),
    };
    println!("{} / {} fixtures / {}", chrome.version, cases.len(), mode);
    let mut viewports = [(360, 640), (768, 800), (1366, 768)];
    if mode == "reverse" {
        viewports.reverse()
    }
    for c in &cases {
        let mut page: Option<Page> = None;
        for (w, h) in viewports {
            let v = View {
                dark: c.dark,
                ..View::new(w, h)
            };
            let mut report = |id: &str,
                              expected: Option<Rect>,
                              got: Option<Rect>,
                              d: f64,
                              ok: bool|
             -> TestResult<()> {
                writeln!(
                    out,
                    "{},{w},{h},{id},{},{},{d:.4},{ok}",
                    c.name,
                    csv_rect(expected),
                    csv_rect(got)
                )?;
                if !ok {
                    println!(
                        "{} {w} {id} error={d:.4} {} -> {}",
                        c.name,
                        csv_rect(expected),
                        csv_rect(got)
                    )
                }
                Ok(())
            };
            let (map, text) = reference(&chrome.measure(&c.html, w, h, c.dark)?);
            let live = matches!(mode.as_str(), "resize" | "reverse");
            if let (true, Some(p)) = (live, &mut page) {
                Page::set_view(p, v)?;
            } else {
                page = Some(Page::new(&browser_layout::Request {
                    html: Some(c.html.clone()),
                    view: v,
                    canvas_fallback: std::env::var_os("LAYOUT_REFERENCE_DEFAULT").is_none(),
                    ..Default::default()
                })?);
            }
            let s = page.as_mut().unwrap().snapshot()?;
            if map.is_empty() {
                return Err(format!("no reference boxes in {}", c.name).into());
            }
            for (id, expected) in map {
                let got = s.by_id(&id).map(|b| b.visual);
                let d = match (expected, got) {
                    (Some(a), Some(b)) => delta(a, b),
                    (None, None) => 0.,
                    _ => -1.,
                };
                let ok = (0.0..=0.5).contains(&d);
                total += 1;
                matches += usize::from(ok);
                report(&id, expected, got, d, ok)?;
            }
            if c.name.starts_with("text-") {
                // A bidi line can have multiple visual runs. Compare their union
                // on each baseline, ignoring glyph ink ascent and descent.
                let mut rows: Vec<Rect> = vec![];
                for frag in text {
                    if frag.width <= 0. {
                        continue;
                    }
                    if let Some(r) = rows
                        .iter_mut()
                        .find(|r| ((r.y + r.height / 2.) - (frag.y + frag.height / 2.)).abs() < 9.)
                    {
                        let end = r.right().max(frag.right());
                        r.x = r.x.min(frag.x);
                        r.width = end - r.x;
                    } else {
                        rows.push(frag)
                    }
                }
                let lines = &s.by_id("copy").unwrap().lines;
                if rows.is_empty() {
                    return Err("no text measurements".into());
                }
                for i in 0..rows.len().max(lines.len()) {
                    let a = rows.get(i).copied();
                    let b = lines.get(i).map(|l| l.bounds);
                    let d = match (a, b) {
                        (Some(a), Some(b)) => (a.x - b.x).abs().max((a.width - b.width).abs()),
                        _ => -1.,
                    };
                    let ok = (0.0..=1.).contains(&d);
                    tc += 1;
                    tm += usize::from(ok);
                    report(&format!("line-{i}"), a, b, d, ok)?;
                }
            }
        }
    }
    out.flush()?;
    println!("Elements {matches}/{total}, text lines {tm}/{tc}");
    Ok(())
}
