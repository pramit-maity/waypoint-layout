#![forbid(unsafe_code)]
use browser_layout::{DEMO, MAX_INPUT, Page, Request, View};
use std::{
    env,
    error::Error,
    fs::File,
    io::{self, Read, Write},
    process::ExitCode,
    thread,
};
type AppResult<T> = Result<T, Box<dyn Error>>;
const HELP: &str = r#"Layout 0.5.0  |  Standalone browser component 6
  layout --demo [options]
  layout file.html [options]       Use - to read HTML on stdin
  layout --request page.json       Accept structured inputs or HTML from JSON
  layout --self-test

  --width W --height H            CSS pixels, default 1280 by 720
  --css file.css                  Append a local stylesheet
  --dark --print                  Select media features
  --scroll-x X --scroll-y Y       Request viewport scroll in CSS pixels
  --time-ms N                     Sample available CSS animation state
  --canvas-fallback               Use canvas fallback content
  --hit X Y                       Print hit information to stderr
  --json file.json                Write snapshot to a new file
  --svg file.svg                  Write geometry map to a new file

With no output option, JSON goes to stdout. No web requests or scripts."#;

fn read(name: &str) -> AppResult<String> {
    let source: Box<dyn Read> = if name == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(File::open(name).map_err(|e| format!("opening {name} ({e})"))?)
    };
    let mut data = Vec::new();
    source.take((MAX_INPUT + 1) as u64).read_to_end(&mut data)?;
    if data.len() > MAX_INPUT {
        return Err("input exceeds 4 MiB".into());
    }
    let text = String::from_utf8(data)?;
    Ok(text
        .strip_prefix('\u{feff}')
        .map_or_else(|| text.clone(), String::from))
}
fn write_new(name: &str, data: &[u8]) -> AppResult<()> {
    let mut out = File::create_new(name).map_err(|e| format!("creating {name} ({e})"))?;
    out.write_all(data)?;
    out.flush()?;
    Ok(())
}
fn self_test() -> AppResult<()> {
    let html = r#"<!doctype html><style>body{margin:0}#row{display:flex;gap:10px}#row div{flex:1;height:40px}
    #board{display:grid;grid-template-columns:100px 1fr;gap:15px}#board div{height:20px}
    #panel{container-type:inline-size}@container(min-width:500px){#label{width:120px}}#ghost{display:none}</style>
    <main id=row><div id=a></div><div id=b></div></main><aside id=board><div></div><div id=c></div></aside>
    <section id=panel><div id=label>Test layout engine</div></section><div id=ghost></div>"#;
    let mut page = Page::from_html(html, View::new(650, 480))?;
    let a = page.snapshot()?;
    let near = |x: f64, y: f64| (x - y).abs() < 0.1;
    let check = |v: bool, label: &str| -> AppResult<()> {
        if !v {
            return Err(format!("failed {label}").into());
        }
        println!("PASS  {label}");
        Ok(())
    };
    check(
        a.by_id("b").is_some_and(|b| near(b.visual.x, 330.)),
        "flex gap",
    )?;
    check(
        a.by_id("c").is_some_and(|b| near(b.visual.width, 535.)),
        "grid tracks",
    )?;
    check(a.by_id("ghost").is_none(), "hidden boxes")?;
    check(
        a.by_id("label")
            .is_some_and(|b| near(b.visual.width, 120.) && !b.lines.is_empty()),
        "container query and lines",
    )?;
    check(
        page.hit_test(10., 20.)?.and_then(|hit| hit.id).as_deref() == Some("a"),
        "hit testing",
    )?;
    page.resize(340, 480)?;
    let b = page.snapshot()?;
    check(
        b.by_id("label").is_some_and(|b| near(b.visual.width, 340.)),
        "resize",
    )?;
    check(!b.changes_since(&a).changed.is_empty(), "layout changes")?;
    let demo = Page::from_html(DEMO, View::new(1120, 770))?.snapshot()?;
    check(
        demo.by_id("notes").is_some() && demo.diagram().contains("Layout map"),
        "example and SVG",
    )?;
    let repaired=Page::from_html(r#"<!doctype html><style>
    body{margin:0;font:16px/20px "Liberation Sans",sans-serif}
    main{position:relative}#mark{width:71px;height:23px;anchor-name:--tag}#tip{position:absolute;position-anchor:--tag;left:anchor(right);top:anchor(bottom);width:16px;height:12px}
    select,input{display:block;font:inherit}#tab{white-space:pre;tab-size:40px}
    </style><main><div id=mark></div><div id=tip></div></main>
    <input id=field size=10><select id=choice><option>M</option><option>Very large</option></select>
    <div id=tab>A&#9;X</div><div id=glyph>X</div>"#,View::new(480,420))?.snapshot()?;
    check(
        repaired
            .by_id("tip")
            .is_some_and(|b| near(b.visual.x, 71.) && near(b.visual.y, 23.)),
        "named CSS anchors",
    )?;
    check(
        repaired
            .by_id("field")
            .is_some_and(|b| near(b.visual.width, 122.)),
        "input size metrics",
    )?;
    check(
        repaired
            .by_id("choice")
            .is_some_and(|b| near(b.visual.width, 95.)),
        "widest dropdown label",
    )?;
    let first_line = |id: &str| {
        repaired
            .by_id(id)
            .and_then(|b| b.lines.first())
            .map(|l| l.bounds.width)
    };
    check(
        first_line("tab")
            .zip(first_line("glyph"))
            .is_some_and(|(tab, glyph)| near(tab - glyph, 40.)),
        "CSS tab stops",
    )?;
    println!("All 12 checks passed.");
    Ok(())
}
fn run() -> AppResult<()> {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_none() {
        println!("{HELP}");
        return Ok(());
    }
    let mut req: Option<Request> = None;
    let mut width = None;
    let mut height = None;
    let mut scroll_x = None;
    let mut scroll_y = None;
    let mut time = None;
    let (mut dark, mut print, mut fallback) = (false, false, false);
    let (mut svg, mut json, mut hit) = (None, None, None);
    let mut css = String::new();
    while let Some(flag) = args.next() {
        let mut arg = || {
            args.next()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "--version" => {
                println!("layout {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--self-test" => return self_test(),
            "--dark" => dark = true,
            "--print" => print = true,
            "--canvas-fallback" => fallback = true,
            "--width" => width = Some(arg()?.parse()?),
            "--height" => height = Some(arg()?.parse()?),
            "--scroll-x" => scroll_x = Some(arg()?.parse()?),
            "--scroll-y" => scroll_y = Some(arg()?.parse()?),
            "--time-ms" => time = Some(arg()?.parse()?),
            "--hit" => hit = Some((arg()?.parse()?, arg()?.parse()?)),
            "--json" => json = Some(arg()?),
            "--svg" => svg = Some(arg()?),
            "--css" => {
                css.push('\n');
                css.push_str(&read(&arg()?)?);
                if css.len() > MAX_INPUT {
                    return Err("stylesheets exceed 4 MiB".into());
                }
            }
            other => {
                if req.is_some() {
                    return Err("choose a single input".into());
                }
                req = Some(match other {
                    "--demo" => Request {
                        html: Some(DEMO.into()),
                        ..Default::default()
                    },
                    "--request" => serde_json::from_str(&read(&arg()?)?)?,
                    "-" => Request {
                        html: Some(read("-")?),
                        ..Default::default()
                    },
                    s if s.starts_with('-') => return Err(format!("unknown option {s}").into()),
                    path => Request {
                        html: Some(read(path)?),
                        ..Default::default()
                    },
                });
            }
        }
    }
    let mut req = req.ok_or("choose --demo, a local HTML file, - or --request")?;
    if json.is_some() && json == svg {
        return Err("use distinct JSON and SVG paths".into());
    }
    let v = &mut req.view;
    v.width = width.unwrap_or(v.width);
    v.height = height.unwrap_or(v.height);
    v.scroll_x = scroll_x.unwrap_or(v.scroll_x);
    v.scroll_y = scroll_y.unwrap_or(v.scroll_y);
    v.time_ms = time.unwrap_or(v.time_ms);
    v.dark |= dark;
    v.print |= print;
    req.canvas_fallback |= fallback;
    req.css.push_str(&css);
    let mut page = Page::new(&req)?;
    let snapshot = page.snapshot()?;
    if let Some((x, y)) = hit {
        eprintln!("Hit {}", serde_json::to_string(&page.hit_test(x, y)?)?)
    }
    for w in &snapshot.warnings {
        eprintln!("Warning  {w}")
    }
    if let Some(ref name) = json {
        write_new(name, &serde_json::to_vec_pretty(&snapshot)?)?
    }
    if let Some(ref name) = svg {
        write_new(name, snapshot.diagram().as_bytes())?
    }
    if json.is_none() && svg.is_none() {
        let mut stdout = io::stdout().lock();
        serde_json::to_writer_pretty(&mut stdout, &snapshot)?;
        writeln!(stdout)?;
    } else {
        eprintln!(
            "{} × {}   {} boxes   {} text lines",
            snapshot.view.width,
            snapshot.view.height,
            snapshot.boxes.len(),
            snapshot.boxes.iter().map(|b| b.lines.len()).sum::<usize>()
        );
    }
    Ok(())
}
fn main() -> ExitCode {
    let worker = thread::Builder::new()
        .name("layout".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(|| run().map_err(|e| e.to_string()));
    let outcome = match worker {
        Ok(t) => t
            .join()
            .unwrap_or_else(|_| Err("layout worker failed".into())),
        Err(e) => Err(e.to_string()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(s) => {
            eprintln!("Layout error  {s}");
            ExitCode::FAILURE
        }
    }
}
