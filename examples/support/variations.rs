//! Additional pages for the four fixes in version 0.2.
use super::cases::Case;

pub fn variations() -> Vec<Case> {
    let mut all = Vec::new();
    let mut add = |name: &str, css: &str, body: &str| {
        let html = format!(
            r#"<!doctype html><meta charset="utf-8"><style>
        body{{margin:0;font:16px/20px "Liberation Sans",sans-serif}}{css}</style>{body}"#
        );
        all.push(Case {
            name: name.to_owned(),
            html,
            dark: false,
        });
    };
    let basic = "<main id=panel><div id=target></div><div id=popup></div></main>";
    let positions = "main{position:relative;height:200px;width:75%}div{position:absolute}#target{width:40%;height:50px;left:12%;top:20px;anchor-name:--origin}#popup{position-anchor:--origin;width:24px;height:15px}";
    for (name, expr) in [
        ("center", "left:anchor(center);top:anchor(center)"),
        ("opposite", "right:anchor(left);bottom:anchor(top)"),
        ("percent", "left:anchor(25%);top:anchor(75%)"),
        (
            "calc",
            "left:calc(anchor(right) + 6px);top:calc(anchor(bottom) - 7px)",
        ),
        (
            "size",
            "left:anchor(left);top:anchor(bottom);width:anchor-size(width);height:anchor-size(height)",
        ),
        (
            "explicit",
            "position-anchor:auto;left:anchor(--origin right);top:anchor(--origin top)",
        ),
        (
            "fallback",
            "left:anchor(--absent right, 15px);top:anchor(--absent center, 10%)",
        ),
        ("inset", "inset:anchor(bottom) auto auto anchor(right)"),
    ] {
        add(
            &format!("position-{name}"),
            &format!("{positions}#popup{{{expr}}}"),
            basic,
        )
    }
    add(
        "position-padded",
        &format!(
            "{positions}main{{margin:26px;padding:20px;border:4px solid}}#popup{{left:anchor(left);top:anchor(bottom)}}"
        ),
        basic,
    );
    add(
        "position-chain",
        "main{position:relative;height:300px}div{width:55px;height:18px;position:absolute}#a{left:42px;top:22px;anchor-name:--root}#b{left:anchor(--root right);top:anchor(--root bottom);anchor-name:--mid}#c{left:anchor(--mid right);top:anchor(--mid bottom)}",
        "<main><div id=a></div><div id=b></div><div id=c></div></main>",
    );
    add(
        "position-flow",
        "main{margin:10px;position:relative}#target{margin-left:17px;width:130px;height:45px;anchor-name:--flow}#popup{position:absolute;left:anchor(--flow left);top:anchor(--flow bottom);width:50px;height:36px}",
        basic,
    );
    for (face, font, px) in [
        ("small", "Sans", 12),
        ("large", "Sans", 20),
        ("serif", "Serif", 16),
        ("mono", "Mono", 16),
    ] {
        add(
            &format!("controls-{face}"),
            &format!(
                r#"input,select{{font:{px}px/1.25 "Liberation {font}";display:block;margin:0}}"#
            ),
            "<input id=a size=1><input id=b size=10><input id=c size=30><select id=d><option>Short</option><option>A wider title</option></select><select id=e><option>M</option></select>",
        );
    }
    add(
        "controls-fixed",
        "input,select{width:137px;height:33px;display:block;box-sizing:border-box;margin:0}",
        "<input id=a size=5><select id=b><option>Unusually long label must fit the fixed width</option></select>",
    );
    for (name, size, content) in [
        ("small", "2", "Go\tthere"),
        ("wide", "8", "A\tB\tC"),
        ("pixels", "36px", "Some\twords"),
        ("flush", "4", "\tAt the start"),
        ("reset", "4", "A\tB\nABCD\tE"),
        ("zero", "0", "No\tgap"),
        ("repeat", "3", "X\t\tY"),
        (
            "wrap",
            "4",
            "A little text before a tab\tand more text after it",
        ),
    ] {
        add(
            &format!("text-tabs-{name}"),
            &format!("#copy{{white-space:pre-wrap;width:125px;tab-size:{size}}}"),
            &format!("<div id=copy>{content}</div>"),
        )
    }
    all
}
