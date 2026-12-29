pub struct Case {
    pub name: String,
    pub html: String,
    pub dark: bool,
}
pub fn cases() -> Vec<Case> {
    let mut all = Vec::new();
    let mut add = |name: &str, css: &str, body: &str| {
        let html = format!(
            r#"<!doctype html><html><head><meta charset="utf-8"><style>
            html,body{{margin:0;padding:0}}body{{font:16px/20px "Liberation Sans", sans-serif}}
            {css}</style></head><body>{body}</body></html>"#
        );
        all.push(Case {
            name: name.into(),
            html,
            dark: name.ends_with("dark"),
        });
    };
    let three = "<section id=wrap><div id=a></div><div id=b></div><div id=c></div></section>";
    let four = "<section id=wrap><div id=a></div><div id=b></div><div id=c></div><div id=d></div></section>";
    add(
        "block-box",
        "section{width:75%;max-width:650px;margin:12px auto;padding:5px 2%;border:3px solid}div{height:35px;margin:8px 2%}#b{box-sizing:border-box;padding:4px;border:2px solid;width:90%}",
        three,
    );
    add(
        "block-collapse",
        "#wrap{margin-top:18px}#a{height:23px;margin:14px 0 20px}#b{margin:11px 0 -6px;height:24px}#c{margin:16px 0;height:26px}",
        three,
    );
    add(
        "block-flow-root",
        "section{display:flow-root;padding:3px}#a{float:left;width:80px;height:97px;margin-right:12px}#b{display:flow-root;height:30px}#c{clear:both;height:20px}",
        three,
    );
    add(
        "block-floats",
        "section{display:flow-root}#a,#b{float:right;width:35%;height:80px}#c{width:45%;float:left;height:55px}",
        three,
    );
    add(
        "block-intrinsic",
        "section{width:max-content}div{width:11ch;height:2em}#b{width:calc(20px + 10rem)}#c{width:22vw}",
        three,
    );
    add(
        "block-logical",
        "section{direction:rtl;padding-inline:14px 28px}div{inline-size:48%;block-size:22px;margin-inline-start:7%}#a{margin-block-end:19px}",
        three,
    );
    add(
        "block-hidden",
        "section{display:contents}#a{width:75px;height:12px}#b{display:none}#c{visibility:hidden;height:22px}",
        three,
    );
    add(
        "block-aspect",
        "div{width:60%;aspect-ratio:16/9;max-height:190px}#b{width:auto;height:78px}#c{aspect-ratio:4/3;min-width:225px}",
        three,
    );
    add(
        "block-calc",
        ":root{--g:14px}section{width:clamp(270px,70%,700px);margin:auto}div{width:calc(100% - 2 * var(--g));height:min(10vh,65px);margin:var(--g)}",
        three,
    );
    add(
        "position-absolute",
        "section{position:relative;border:4px solid;padding:18px;height:142px;margin:10px}div{position:absolute}#a{inset:12px 15% 34% 12px}#b{right:8px;bottom:9px;width:17%;height:28%}#c{inset:0;width:50px;height:24px;margin:auto}",
        three,
    );
    add(
        "position-fixed",
        "section{height:900px}div{position:fixed;width:40px;height:20px}#a{top:10%;left:12%}#b{bottom:20px;right:2vw}#c{top:6px;right:11px}",
        three,
    );
    add(
        "position-relative",
        "div{position:relative;height:36px;width:68%}#a{left:13px;top:6px}#b{right:7%}#c{bottom:8px}",
        three,
    );
    add(
        "position-transform",
        "section{width:260px;transform-origin:0 0;transform:translate(14px,22px) scale(.85)}div{width:88px;height:30px}#a{transform:rotate(25deg)}#b{transform:translateX(15%)}",
        three,
    );
    add(
        "position-sticky",
        "section{height:920px}div{position:sticky;top:12px;width:35%;height:38px}",
        three,
    );
    add(
        "position-overflow",
        "section{overflow:auto;width:80%;height:90px;padding:14px;border:3px solid}div{width:120%;height:58px}",
        three,
    );
    for axis in ["row", "column", "row-reverse", "column-reverse"] {
        for align in [
            "start",
            "center",
            "space-between",
            "space-around",
            "space-evenly",
            "end",
        ] {
            add(
                &format!("flex-{axis}-{align}"),
                &format!(
                    "section{{display:flex;flex-direction:{axis};justify-content:{align};height:215px;gap:9px;padding:8px;align-items:center}}div{{width:54px;height:38px}}#b{{order:-1;width:73px;height:26px;align-self:end}}"
                ),
                three,
            )
        }
    }
    add(
        "flex-grow",
        "section{display:flex;gap:2vw;padding:11px}div{flex:1 1 24px;min-width:42px;height:55px}#b{flex-grow:3;max-width:240px}#c{flex-shrink:0}",
        three,
    );
    add(
        "flex-shrink",
        "section{display:flex;width:92%}div{width:440px;height:28px;flex-shrink:2}#b{flex-shrink:1;min-width:40px}#a{max-width:157px}",
        three,
    );
    add(
        "flex-wrap",
        "section{display:flex;flex-wrap:wrap;gap:11px 7px;align-content:space-around;height:280px}div{flex:1 0 150px;height:42px}",
        four,
    );
    add(
        "flex-rtl",
        "section{display:flex;direction:rtl;gap:9px}div{width:57px;height:27px}#b{margin-inline-start:auto}",
        three,
    );
    add(
        "flex-baseline",
        "section{display:flex;align-items:baseline;gap:15px}#a{font-size:28px;line-height:34px}#b{padding:14px}#c{font-size:10px}",
        "<section id=wrap><div id=a>Title</div><div id=b>Body</div><div id=c>More</div></section>",
    );
    for (name, columns) in [
        ("fraction", "1fr 2fr 1fr"),
        ("minmax", "minmax(64px,1fr) 3fr 50px"),
        ("repeat", "repeat(3,minmax(0,1fr))"),
        ("auto-fit", "repeat(auto-fit,minmax(108px,1fr))"),
        ("auto-fill", "repeat(auto-fill,minmax(108px,1fr))"),
        ("fixed", "72px 76px 85px"),
        ("percent", "20% 40% auto"),
    ] {
        for place in ["stretch", "center", "end"] {
            add(
                &format!("grid-{name}-{place}"),
                &format!(
                    "section{{display:grid;grid-template-columns:{columns};gap:11px 8px;grid-auto-rows:62px;padding:10px;place-items:{place}}}div{{min-width:27px;min-height:24px}}#b{{width:28px;height:37px}}"
                ),
                four,
            )
        }
    }
    add(
        "grid-areas",
        "section{display:grid;grid-template:'a a' 36px 'b c' 1fr 'd d' 22px / minmax(90px,20%) 1fr;gap:11px;height:260px}#a{grid-area:a}#b{grid-area:b}#c{grid-area:c}#d{grid-area:d}",
        four,
    );
    add(
        "grid-dense",
        "section{display:grid;grid-auto-flow:row dense;grid-template-columns:repeat(3,1fr);grid-auto-rows:54px;gap:6px}#a,#b{grid-column:span 2}#c{grid-row:span 2}",
        four,
    );
    add(
        "grid-subgrid",
        "main{display:grid;grid-template-columns:64px 1fr 23%;gap:9px}section{display:grid;grid-column:1/-1;grid-template-columns:subgrid}div{height:60px}",
        &format!("<main id=parent>{three}</main>"),
    );
    add(
        "grid-absolute",
        "section{position:relative;display:grid;grid-template:54px 90px / 100px 1fr;gap:10px}#c{grid-area:2/2/3/3;position:absolute;inset:5px}",
        three,
    );
    add(
        "flow-columns",
        "section{columns:3;column-gap:10px}div{height:48px;break-inside:avoid}",
        three,
    );
    add(
        "flow-table",
        "table{border-spacing:5px;width:90%}td{height:35px;padding:7px}#a{width:28%}",
        "<table id=wrap><tr><td id=a>A</td><td id=b>B</td></tr><tr><td colspan=2 id=c>C</td></tr></table>",
    );
    add(
        "flow-table-fixed",
        "table{width:80%;border-collapse:collapse;table-layout:fixed}td{border:2px solid;padding:3px}#a{width:80px}",
        "<table id=wrap><tr><td id=a rowspan=2>A</td><td id=b>B</td></tr><tr><td id=c>C</td></tr></table>",
    );
    add(
        "flow-list",
        "ol{padding-inline-start:40px}li{padding:2px 5px}",
        "<ol id=wrap><li id=a>Alpha</li><li id=b>Beta</li></ol>",
    );
    add(
        "flow-replaced",
        "img,canvas,svg{display:block;max-width:100%;height:auto}",
        "<img id=a width=256 height=136><canvas id=b width=400 height=200></canvas><svg id=c width='180' height='90' viewBox='0 0 180 90'></svg>",
    );
    for dir in ["vertical-rl", "vertical-lr"] {
        add(
            &format!("flow-{dir}"),
            &format!(
                "section{{writing-mode:{dir};inline-size:185px;block-size:260px;padding:5px}}div{{block-size:40px;inline-size:80%;margin:7px}}"
            ),
            three,
        )
    }
    add(
        "responsive-viewport",
        "section{display:flex;gap:1vw}div{width:25vw;height:12vh}@media (max-width:600px){section{flex-direction:column}div{width:90vw}}",
        three,
    );
    add(
        "responsive-range",
        "section{padding:6px}div{width:25%;height:14px}@media (500px <= width < 900px){div{width:40%;height:8vh}}",
        three,
    );
    add(
        "responsive-dark",
        "div{width:41px;height:29px}@media (prefers-color-scheme:dark){div{width:53%;height:48px}}",
        three,
    );
    add(
        "responsive-container",
        "section{container-type:inline-size;width:72%}div{height:18px;width:100%}@container (min-width:400px){div{width:50%;height:36px}}",
        three,
    );
    add(
        "responsive-units",
        "section{container-type:inline-size;width:75%}div{height:6dvh;width:35cqw}#c{width:50svw}",
        three,
    );
    add(
        "responsive-selectors",
        "div{height:10px;width:30%}section:has(#c)>:is(#a,#c){height:42px}section>div:nth-child(even){width:65%}",
        three,
    );
    for (name, css, text) in [
        (
            "latin",
            "",
            "An independent layout engine can position text across several lines with precise spacing.",
        ),
        (
            "center",
            "text-align:center",
            "The stars in the sky are small and bright. A quiet night in Kolkata.",
        ),
        (
            "right",
            "text-align:right;padding:8px;border:1px solid",
            "The quick brown fox jumps over the lazy dog and runs away.",
        ),
        (
            "spaces",
            "white-space:pre-wrap",
            "A   wide    sky\nOne   more    line\nThe end",
        ),
        (
            "long",
            "overflow-wrap:anywhere",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
        ),
        (
            "nowrap",
            "white-space:nowrap;overflow:hidden",
            "A very long line that must stay on one row even inside the narrow viewport.",
        ),
        (
            "spacing",
            "letter-spacing:1px;word-spacing:3px",
            "Open the door to another world and return home after dark.",
        ),
        (
            "mono",
            "font-family:'Liberation Mono',monospace",
            "static fn main() {} sample code test 0123456789",
        ),
        (
            "bangla",
            "font-family:'Noto Sans Bengali',sans-serif",
            "আমার সোনার বাংলা আমি তোমায় ভালোবাসি। বাংলা ভাষা আমার প্রিয়।",
        ),
        (
            "devanagari",
            "font-family:'Noto Sans Devanagari',sans-serif",
            "भारत की अनेक भाषाएँ हमारी पहचान हैं।",
        ),
        (
            "arabic",
            "font-family:'Noto Sans Arabic',sans-serif;direction:rtl",
            "مرحبا بالعالم هذه تجربة لقياس عرض النص العربي",
        ),
        (
            "bidi",
            "font-family:'Liberation Sans','Noto Sans Hebrew';direction:rtl",
            "Hello שלום עולם 123 welcome to the browser",
        ),
        (
            "indent",
            "text-indent:2em",
            "We travel from the river to the mountains and back again at dawn.",
        ),
    ] {
        add(
            &format!("text-{name}"),
            &format!("#copy{{width:clamp(130px,42vw,400px);line-height:26px;{css}}}"),
            &format!("<div id=copy>{text}</div>"),
        );
    }
    all
}

/// A separate challenge set. Keep it separate from the original five runs so
/// that their denominator, thresholds and input pages remain reproducible.
pub fn extended() -> Vec<Case> {
    let mut out = vec![];
    let standard = "<main id=board><div id=a>A</div><div id=b>B</div><div id=c>C</div></main>";
    let mut add = |name: &str, css: &str, body: &str| {
        let html = format!(
            r#"<!doctype html><meta charset=utf-8><style>body{{margin:0;font:16px/20px "Liberation Sans",sans-serif}}{css}</style>{body}"#
        );
        out.push(Case {
            name: name.to_string(),
            html,
            dark: false,
        })
    };
    add(
        "nested-css",
        "main{width:80%;display:flex;gap:10px;&>div{flex:1;&:last-child{flex:2}}}",
        standard,
    );
    add(
        "cascade-layers",
        "@layer a,b;@layer b{div{margin:7px;width:34%}}@layer a{div{width:80%}}#c{width:revert-layer}",
        standard,
    );
    add(
        "scope",
        "div{width:60%}@scope (main) to (#b){div{width:45%}}",
        standard,
    );
    add(
        "named-query",
        "main{container:rail / inline-size;width:70%;padding:11px}div{width:25%}@container rail (width>400px){div{width:12cqi}}",
        standard,
    );
    add(
        "nested-containers",
        "main,section{container-type:inline-size;width:70%}div{width:60cqi}@container (inline-size >= 360px){div{height:90px}}",
        "<main id=board><section id=a><div id=b></div></section><div id=c></div></main>",
    );
    add(
        "grid-track-names",
        "main{display:grid;grid-template-columns:[start] minmax(110px,1fr) [mid] 2fr [end];gap:9px}#a{grid-column:mid/end}#c{grid-column:start/end}",
        standard,
    );
    add(
        "grid-row-inheritance",
        "main{display:grid;grid-template-rows:32px 66px 43px;row-gap:7px}section{display:grid;grid-row:1/-1;grid-template-rows:subgrid}",
        "<main id=board><section id=track><div id=a>A</div><div id=b>B</div><div id=c>C</div></section></main>",
    );
    add(
        "flex-in-grid",
        "main{display:grid;grid-template-columns:25% 1fr;gap:20px}section{display:flex;gap:5px}div{flex:1}#b{flex:3}",
        "<main id=board><aside id=nav>Home</aside><section id=track><div id=a>A</div><div id=b>B</div><div id=c>C</div></section></main>",
    );
    add(
        "contents",
        "main{display:flex;gap:14px}section{display:contents}div{flex:1}",
        "<main id=board><section id=x><div id=a>A</div><div id=b>B</div></section><div id=c>C</div></main>",
    );
    add(
        "fit-content",
        "main{width:75%}div{width:fit-content;padding:3px}#b{width:max-content}#c{width:min-content}",
        "<main id=board><div id=a>Measure this heading</div><div id=b>Intrinsic widths</div><div id=c>Multiple text runs</div></main>",
    );
    add(
        "initial-letter",
        "main{width:215px}main::first-letter{float:left;font-size:40px;line-height:45px}",
        "<main id=board>Letter shapes force the first line to change its size in this small paragraph.</main>",
    );
    add(
        "typographic-units",
        "div{width:15ch;height:2lh;margin-block:1ex}#b{width:13em}#c{width:20rem}",
        standard,
    );
    add(
        "vertical-mixed",
        "main{writing-mode:vertical-rl;inline-size:160px;block-size:260px}div{padding-inline:8px;border-block:2px solid}#b{writing-mode:horizontal-tb}",
        standard,
    );
    add(
        "text-balance",
        "#copy{width:275px;text-wrap:balance}",
        "<div id=copy>A flexible heading for the local weather station</div>",
    );
    add(
        "text-breaks",
        "#copy{width:156px;overflow-wrap:anywhere}",
        "<div id=copy>Anextremelylongunbrokensamplewordthatneedstowrap</div>",
    );
    add(
        "text-prewrap",
        "#copy{width:195px;white-space:pre-wrap;tab-size:4}",
        "<div id=copy>One\t two  three\nfour five   six\nseven</div>",
    );
    add(
        "multicol-text",
        "main{columns:3;column-gap:15px;width:86%}div{break-inside:avoid}",
        "<main id=board><div id=a>The quiet hills, the breaking dawn.</div><div id=b>Listen to the song of summer in the trees.</div><div id=c>Another long day of work ahead.</div></main>",
    );
    add(
        "scrollbar-gutter",
        "main{height:90px;overflow-y:scroll;scrollbar-gutter:stable both-edges}div{height:80px}",
        standard,
    );
    add(
        "nested-transforms",
        "main{width:68%;transform:translate(12px,15px) scale(0.9)}div{width:42%;height:40px}#c{transform:rotate(8deg)}",
        standard,
    );
    add(
        "position-inset",
        "main{position:relative;height:300px}div{position:absolute;inset:15px 10% 32px 30px}#b{inset:auto 8px 8px auto}#c{width:100px;height:50px;inset:0;margin:auto}",
        standard,
    );
    add(
        "shape-outside",
        "main{width:260px}aside{float:left;width:95px;height:92px;shape-outside:circle(50%)}",
        "<main id=board><aside id=a></aside><p id=b>One small step along the path around the old oak tree is enough to get started.</p></main>",
    );
    add(
        "contain-size",
        "main{contain:size;contain-intrinsic-size:225px 90px}div{height:56px}",
        standard,
    );
    add(
        "anchor-placement",
        "main{position:relative;height:300px}#a{position:absolute;inset:33px auto auto 60px;width:80px;anchor-name:--mark}#b{position:absolute;position-anchor:--mark;left:anchor(right);top:anchor(bottom)}",
        standard,
    );
    add(
        "details",
        "summary{height:26px}div{padding:14px}",
        "<details id=board><summary id=a>Heading</summary><div id=b>Hidden</div></details><details id=x open><summary id=c>Open</summary><div id=d>Shown</div></details>",
    );
    add(
        "forms",
        "input,button,select{font:inherit;display:block;margin:6px}",
        "<input id=a value=Sample><button id=b>Send</button><select id=c><option>Small</option><option>Very large</option></select>",
    );
    add(
        "table-odd",
        "table{width:82%;table-layout:fixed;border-collapse:collapse}td{padding:4px;border:1px solid}",
        "<table id=board><tr><td id=a>One</td><td id=b>Two</td></tr><tr><td colspan=2 id=c>Three</td></tr></table>",
    );
    out.push(Case {
        name: "observatory".into(),
        html: browser_layout::DEMO.into(),
        dark: false,
    });
    out
}
