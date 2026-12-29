use browser_layout::*;

fn page(markup: &str) -> Page {
    Page::from_html(
        &format!(
            "<!doctype html><style>body{{margin:0;font:16px/20px sans-serif}}</style>{markup}"
        ),
        View::new(600, 360),
    )
    .unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.1, "expected {b}, got {a}")
}
fn rect(p: &mut Page, id: &str) -> Rect {
    p.snapshot().unwrap().by_id(id).unwrap().visual
}

#[test]
fn edges() {
    let s =
        page("<div id=x style='width:120px;height:30px;padding:2px 8px;border:3px solid'></div>")
            .snapshot()
            .unwrap();
    let b = s.by_id("x").unwrap();
    close(b.content_box.width, 120.);
    close(b.padding_box.height, 34.);
    close(b.border_box.width, 142.);
    close(b.content_box.x, 11.);
}
#[test]
fn margins_collapse() {
    let mut p = page(
        "<div style='height:25px;margin-bottom:14px'></div><div id=x style='margin-top:10px'>X</div>",
    );
    close(rect(&mut p, "x").y, 39.);
}
#[test]
fn flex_reflow() {
    let mut p = page(
        "<style>main{display:flex;gap:10px}div{flex:1}</style><main><div id=a></div><div id=b></div></main>",
    );
    let a = p.snapshot().unwrap();
    let key = a.by_id("b").unwrap().key;
    close(a.by_key(key).unwrap().visual.x, 305.);
    p.resize(310, 320).unwrap();
    let b = p.snapshot().unwrap();
    close(b.by_key(key).unwrap().visual.x, 160.);
    assert!(b.changes_since(&a).changed.contains(&key));
    assert_eq!(p.snapshot().unwrap().generation, b.generation);
}
#[test]
fn inherited_tracks_update() {
    let mut p = page(
        "<style>main{display:grid;grid-template-columns:1fr 2fr;gap:12px}section{display:grid;grid-column:1/-1;grid-template-columns:subgrid}</style><main><section id=child><span id=x>X</span><span id=y>Y</span></section></main>",
    );
    close(rect(&mut p, "y").x, 208.);
    p.resize(312, 200).unwrap();
    close(rect(&mut p, "y").x, 112.);
    p.set_property("child", "grid-template-columns", Some("42px 1fr"))
        .unwrap();
    close(rect(&mut p, "x").width, 42.);
}
#[test]
fn container_resize() {
    let mut p = page(
        "<style>div{container-type:inline-size;width:80%}section{width:10px}@container (width>=400px){section{width:25cqi}}</style><div><section id=x></section></div>",
    );
    for (w, x) in [(600, 120.), (420, 10.), (900, 180.), (250, 10.)] {
        p.resize(w, 400).unwrap();
        close(rect(&mut p, "x").width, x);
    }
}
#[test]
fn updates_restore_cascade() {
    let mut p = page("<style>#x{width:10%}</style><div id=x></div>");
    close(rect(&mut p, "x").width, 60.);
    p.set_property("x", "width", Some("32px")).unwrap();
    close(rect(&mut p, "x").width, 32.);
    p.set_property("x", "width", None).unwrap();
    close(rect(&mut p, "x").width, 60.);
    assert!(p.set_property("x", "width", Some("no-length")).is_err());
}
#[test]
fn changes_text_and_reflows() {
    let mut p =
        page("<div id=x style='width:86px'><em id=e>Hi</em></div><main id=next>After</main>");
    let before = p.snapshot().unwrap();
    p.set_text("x", "This test string should wrap over several new lines.")
        .unwrap();
    let after = p.snapshot().unwrap();
    assert!(after.by_id("x").unwrap().lines.len() > 2);
    assert!(after.by_id("next").unwrap().visual.y > before.by_id("next").unwrap().visual.y);
    assert!(after.by_id("e").is_none());
    assert!(
        after
            .changes_since(&before)
            .removed
            .contains(&before.by_id("e").unwrap().key)
    );
}
#[test]
fn supplied_image_and_updates() {
    let mut p =
        page("<img id=x style='display:block;width:160px;height:auto'><div id=next>After</div>");
    p.set_image_size(
        "x",
        MediaSize {
            width: 640,
            height: 320,
        },
    )
    .unwrap();
    close(rect(&mut p, "next").y, 80.);
    p.set_image_size(
        "x",
        MediaSize {
            width: 400,
            height: 500,
        },
    )
    .unwrap();
    close(rect(&mut p, "next").y, 200.);
    assert!(
        p.set_image_size(
            "next",
            MediaSize {
                width: 100,
                height: 100
            }
        )
        .is_err()
    );
}
#[test]
fn html_dimensions() {
    let mut p =
        page("<img id=x width=176 height=99 style='display:block;max-width:100%;height:auto'>");
    p.resize(128, 200).unwrap();
    close(rect(&mut p, "x").height, 72.);
}
#[test]
fn sticky_scroll_boundaries() {
    let mut p = page(
        "<main style='height:420px'><article id=x style='position:sticky;top:13px;height:50px'>A</article></main><div style='height:800px'></div>",
    );
    for (y, expect) in [(120., 13.), (180., 13.), (390., -20.), (0., 13.)] {
        p.set_view(View {
            scroll_y: y,
            ..p.view()
        })
        .unwrap();
        close(rect(&mut p, "x").y, expect);
    }
}
#[test]
fn fixed_while_scrolling() {
    let mut p = page(
        "<div style='height:1600px'></div><div id=x style='position:fixed;top:20px;right:14px;width:32px;height:20px'></div>",
    );
    p.set_view(View {
        scroll_y: 150.,
        ..p.view()
    })
    .unwrap();
    let s = p.snapshot().unwrap();
    close(s.actual_scroll[1], 150.);
    close(s.by_id("x").unwrap().visual.y, 20.);
    close(s.by_id("x").unwrap().visual.x, 554.);
}
#[test]
fn transformed_hit() {
    let mut p =
        page("<div id=x style='width:48px;height:22px;transform:translate(90px,22px)'></div>");
    close(rect(&mut p, "x").x, 90.);
    assert_eq!(
        p.hit_test(106., 30.).unwrap().unwrap().id.as_deref(),
        Some("x")
    );
    assert!(p.hit_test(f32::NAN, 0.).is_err());
}
#[test]
fn selectors_and_display() {
    let mut p = page(
        "<style>div:has(em){width:42px}#hide{display:none}</style><div id=x><em>A</em></div><div id=hide>hidden</div>",
    );
    close(rect(&mut p, "x").width, 42.);
    assert_eq!(p.query("div > em").unwrap().len(), 1);
    assert!(p.snapshot().unwrap().by_id("hide").is_none());
    assert_eq!(p.computed("x", "display").unwrap(), "block");
}
#[test]
fn prefers_dark() {
    let mut p = page(
        "<style>#x{height:20px}@media(prefers-color-scheme:dark){#x{height:45px}}</style><div id=x></div>",
    );
    close(rect(&mut p, "x").height, 20.);
    p.set_view(View {
        dark: true,
        ..p.view()
    })
    .unwrap();
    close(rect(&mut p, "x").height, 45.);
}
#[test]
fn print_media() {
    let s = Page::from_html(
        "<!doctype html><style>@media print{#x{display:none}}</style><div id=x>Screen only</div>",
        View {
            print: true,
            ..View::default()
        },
    )
    .unwrap()
    .snapshot()
    .unwrap();
    assert!(s.by_id("x").is_none());
}
#[test]
fn scripts_inert_and_missing_assets() {
    let s=page("<link rel=stylesheet href='https://invalid.invalid/site.css'><script>throw 0</script><img id=logo src='https://invalid.invalid/test.png'><div id=x>Works</div>").snapshot().unwrap();
    assert!(s.by_id("x").is_some());
    assert!(s.warnings.len() >= 3, "{:?}", s.warnings);
}
#[test]
fn alternative_input() {
    let req: Request = serde_json::from_str(include_str!("../examples/styled.json")).unwrap();
    let s = layout(&req).unwrap();
    let photo = s.by_id("photo").unwrap();
    close(photo.content_box.height, photo.content_box.width * 9. / 16.);
    assert!(s.by_id("caption").unwrap().visual.x > photo.visual.right());
}
#[test]
fn mixed_scripts() {
    let s = page("<div id=x dir=rtl>مرحبا بالعالم 123</div><div id=y>বাংলা पाठ</div>")
        .snapshot()
        .unwrap();
    assert!(s.by_id("x").unwrap().lines[0].runs.iter().any(|r| r.rtl));
    assert!(
        s.by_id("y").unwrap().lines[0]
            .runs
            .iter()
            .map(|r| r.glyph_count)
            .sum::<usize>()
            > 0
    );
}
#[test]
fn escape_diagram_text() {
    let mut p = page("<div id=x></div>");
    p.set_text("x", "<script> & a > b").unwrap();
    let img = p.snapshot().unwrap().diagram();
    assert!(!img.contains("<script>"));
    assert!(img.contains("&lt;script&gt;"));
}
#[test]
fn canvas_modes() {
    let mut r=Request{html:Some("<!doctype html><style>body{margin:0}canvas{display:block}</style><canvas id=x width=240 height=120><div id=f>Alternative</div></canvas>".into()),..Default::default()};
    close(layout(&r).unwrap().by_id("x").unwrap().visual.width, 240.);
    r.canvas_fallback = true;
    let s = layout(&r).unwrap();
    assert!(s.by_id("f").is_some());
    close(s.by_id("x").unwrap().visual.width, 1280.);
}
#[test]
fn invalid_input() {
    assert!(layout(&Request::default()).is_err());
    assert!(layout_html("ok", 0, 8).is_err());
    assert!(layout_html("ok", 100, 40_000).is_err());
    assert!(layout_html(&"x".repeat(MAX_INPUT + 1), 200, 100).is_err());
    assert!(layout_html(&"<div>".repeat(300), 200, 100).is_err());
    assert!(serde_json::from_str::<Request>(r#"{"html":"x","typo":10}"#).is_err());
    let mut s = page("<p>OK</p>");
    assert!(s.set_text("unknown", "text").is_err());
}
#[test]
fn responsive_demo() {
    let mut p = Page::from_html(DEMO, View::new(1200, 750)).unwrap();
    assert!(rect(&mut p, "notes").x > rect(&mut p, "schedule").right());
    p.resize(360, 800).unwrap();
    assert!(rect(&mut p, "notes").y > rect(&mut p, "schedule").bottom());
}
