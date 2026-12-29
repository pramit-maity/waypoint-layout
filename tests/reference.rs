//! Compare against Chromium coordinates, including every mismatch from v1.
//! The historical results column never changes an allowed tolerance.
#[path = "../examples/support/cases.rs"]
mod cases;
use browser_layout::{Page, Rect, Request, View};
use std::collections::{HashMap, HashSet};

fn replay(fixtures: Vec<cases::Case>, csv: &str, fallback: bool, total: usize) {
    let mut data: HashMap<(String, u32), Vec<Vec<&str>>> = HashMap::new();
    let mut keys = HashSet::new();

    for row in csv.lines().skip(1) {
        let f: Vec<_> = row.split(',').collect();
        assert_eq!(f.len(), 14);
        assert!(keys.insert((f[0], f[1], f[3])));

        data.entry((f[0].to_owned(), f[1].parse().unwrap()))
            .or_default()
            .push(f);
    }
    assert_eq!(keys.len(), total);

    for c in fixtures {
        let view = View {
            dark: c.dark,
            ..View::new(360, 640)
        };
        let mut page = Page::new(&Request {
            html: Some(c.html),
            view,
            canvas_fallback: fallback,
            ..Default::default()
        })
        .unwrap();
        for (width, height) in [(360, 640), (768, 800), (1366, 768)] {
            if width != 360 {
                page.resize(width, height).unwrap()
            }
            let s = page.snapshot().unwrap();
            let rows = data.remove(&(c.name.clone(), width)).unwrap();
            let mut n = 0;
            for f in rows {
                assert_eq!(f[2], height.to_string());
                let id = f[3];
                let index = id
                    .strip_prefix("line-")
                    .map(|x| x.parse::<usize>().unwrap());
                let r: Option<Rect> = if let Some(i) = index {
                    n += 1;
                    s.by_id("copy").unwrap().lines.get(i).map(|l| l.bounds)
                } else {
                    s.by_id(id).map(|b| b.visual)
                };
                let context = format!("{} @ {width} {id}", c.name);
                if f[4].is_empty() {
                    assert!(r.is_none(), "{context} unexpected box");
                    continue;
                }
                let b = r.unwrap_or_else(|| panic!("{context} missing box"));
                let max = if index.is_some() { 1.0 } else { 0.5 };
                for (i, v) in [b.x, b.y, b.width, b.height].into_iter().enumerate() {
                    if index.is_some() && i % 2 == 1 {
                        continue;
                    }
                    let wanted = f[4 + i].parse::<f64>().unwrap();
                    // Allow only the half-unit rounding of the four-decimal reference.
                    assert!(
                        (wanted - v).abs() <= max + 0.00005,
                        "{context} axis {i} expected {wanted} ± {max}, got {v}"
                    );
                }
            }
            if n > 0 {
                assert_eq!(
                    n,
                    s.by_id("copy").unwrap().lines.len(),
                    "{} {width}",
                    c.name
                )
            }
        }
    }
    assert!(data.is_empty());
}
#[test]
fn baseline_geometry() {
    replay(
        cases::cases(),
        include_str!("../verification/round5.csv"),
        true,
        1186,
    );
}
#[test]
fn extended_geometry_including_all_previous_failures() {
    replay(
        cases::extended(),
        include_str!("../verification/challenge4.csv"),
        false,
        360,
    );
}

#[path = "../examples/support/variations.rs"]
mod variations;
#[test]
fn additional_geometry() {
    replay(
        variations::variations(),
        include_str!("../verification/variations.csv"),
        false,
        222,
    );
}
