use browser_layout::{Page, Snapshot, View};
fn page(body: &str) -> Page {
    Page::from_html(&format!(r#"<!doctype html><style>body{{margin:0; font:16px/20px "Liberation Sans",sans-serif}}</style>{body}"#), View::new(600,480)).unwrap()
}
fn x(s: &Snapshot, name: &str) -> f64 {
    s.by_id(name).unwrap().visual.x
}
fn width(s: &Snapshot, name: &str) -> f64 {
    s.by_id(name).unwrap().visual.width
}
fn near(found: f64, want: f64) {
    assert!((found - want).abs() < 0.1, "{found} does not match {want}")
}
#[test]
fn anchor_reflows_after_resize_and_live_edits() {
    let mut p = page(
        "<style>main{position:relative}#origin{anchor-name:--icon;width:25%;height:45px}#flyout{position:absolute;position-anchor:--icon;top:anchor(bottom);left:anchor(right);width:anchor-size(width);height:20px}</style><main><div id=origin></div><div id=flyout></div></main>",
    );
    for w in [600, 400, 750, 440] {
        p.resize(w, 480).unwrap();
        let s = p.snapshot().unwrap();
        near(x(&s, "flyout"), w as f64 / 4.);
        near(width(&s, "flyout"), w as f64 / 4.);
    }
    p.set_property("origin", "width", Some("64px")).unwrap();
    let s = p.snapshot().unwrap();
    near(x(&s, "flyout"), 64.);
    near(width(&s, "flyout"), 64.);
    assert_eq!(
        p.hit_test(68., 49.).unwrap().unwrap().id.as_deref(),
        Some("flyout")
    );
    p.set_property("flyout", "left", Some("15px")).unwrap();
    near(x(&p.snapshot().unwrap(), "flyout"), 15.);
    p.set_property("flyout", "left", None).unwrap();
    near(x(&p.snapshot().unwrap(), "flyout"), 64.);
}
#[test]
fn scoped_anchor_names() {
    let mut p = page(
        "<style>main{position:relative;anchor-scope:--x}article{anchor-name:--x;height:40px}aside{position:absolute;left:anchor(--x right);top:anchor(--x top);height:10px;width:30px}</style><main><article style='width:35px'></article><aside id=a></aside></main><main><article style='width:131px'></article><aside id=b></aside></main>",
    );
    let s = p.snapshot().unwrap();
    near(x(&s, "a"), 35.);
    near(x(&s, "b"), 131.);
}
#[test]
fn inline_anchor_declarations_restore() {
    let mut p = page(
        "<main style='position:relative'><div style='width:30%;height:16px;anchor-name:--a'></div><div id=f style='position:absolute;left:anchor(--a right);top:anchor(--a bottom);width:20px;height:12px'></div></main>",
    );
    for w in [600, 300, 500, 320] {
        p.resize(w, 480).unwrap();
        near(x(&p.snapshot().unwrap(), "f"), 0.30 * w as f64)
    }
}
#[test]
fn missing_and_hidden_anchors() {
    let mut p = page(
        "<style>main{position:relative}#a{anchor-name:--a;width:80px;height:22px}#b{position:absolute;left:anchor(--a right, 38px);top:anchor(--a bottom, 14px);height:48px;width:32px}</style><main><div id=a></div><div id=b></div></main>",
    );
    near(x(&p.snapshot().unwrap(), "b"), 80.);
    p.set_property("a", "display", Some("none")).unwrap();
    near(x(&p.snapshot().unwrap(), "b"), 38.);
    p.set_property("a", "display", None).unwrap();
    near(x(&p.snapshot().unwrap(), "b"), 80.);
}
#[test]
fn select_options_change_intrinsic_width() {
    let mut p = page(
        "<select id=menu style='font:inherit;display:block'><option>Ab</option><option id=value>CD</option></select>",
    );
    let original = width(&p.snapshot().unwrap(), "menu");
    p.set_text("value", "Lengthy dropdown label").unwrap();
    let wider = width(&p.snapshot().unwrap(), "menu");
    assert!(wider > original + 40., "{original} {wider}");
    p.set_text("value", "CD").unwrap();
    near(width(&p.snapshot().unwrap(), "menu"), original);
}
#[test]
fn input_width_uses_size_and_font() {
    let mut p = page(
        "<style>input{display:block;font:inherit}</style><input id=a size=5><input id=b size=10><input id=c size=25>",
    );
    let s = p.snapshot().unwrap();
    assert!(width(&s, "a") < width(&s, "b"));
    assert!(width(&s, "b") < width(&s, "c"));
    p.set_property("a", "font-size", Some("32px")).unwrap();
    assert!(width(&p.snapshot().unwrap(), "a") > width(&s, "a") * 1.5);
}
#[test]
fn numeric_and_physical_tabs_track_run_advances() {
    let mut p = page(
        "<div id=line style='white-space:pre-wrap;tab-size:40px'>A\tX\nB\tX</div><div id=x>X</div>",
    );
    let s = p.snapshot().unwrap();
    let glyph = s.by_id("x").unwrap().lines[0].bounds.width;
    for line in &s.by_id("line").unwrap().lines {
        near(line.bounds.width, 40. + glyph);
        near(
            line.bounds.width,
            line.runs.iter().map(|r| r.advance as f64).sum(),
        );
    }
    p.set_property("line", "tab-size", Some("60px")).unwrap();
    near(
        p.snapshot().unwrap().by_id("line").unwrap().lines[0]
            .bounds
            .width,
        60. + glyph,
    );
}
#[test]
fn collapsed_text_does_not_expand_tabs() {
    let mut p = page("<div id=a style='tab-size:80px'>A\tB</div><div id=b>A B</div>");
    let s = p.snapshot().unwrap();
    near(
        s.by_id("a").unwrap().lines[0].bounds.width,
        s.by_id("b").unwrap().lines[0].bounds.width,
    );
}
