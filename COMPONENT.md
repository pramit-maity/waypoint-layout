# Component 6 · Browser layout v2

This standalone Rust library and command-line tool calculates where page elements and text lines go. It accepts a local UTF-8 HTML document or a styled tree and produces a JSON snapshot in CSS pixels. The SVG inspector draws that geometry. The package is independent of browser components 1–5.

## What changed in version 0.2

The Rust layout passes now evaluate named CSS anchors, including physical and percentage sides, ordinary fallbacks, size references and short dependency chains. Text input sizing uses font metrics and the HTML size attribute. A closed dropdown measures its longest label. Preserved tabs align to line-relative stops and retain their original byte offsets. Updating tab size invalidates the line layout.

The [comparison report](verification/RESULTS.md) covers all 12 previously failing checks, including direct links to their before and after results. The original 122 documents are unchanged. There are also 24 new pages in a separate suite.

## Try it on Windows x64

Extract the whole ZIP to a short path such as `C:\dev`. Open the extracted `browser-layout` folder in Explorer, click the address bar, type `powershell` and press Enter. The bundled executable needs no Rust installation. The executable is an unsigned development build.

```powershell
.\layout.exe --self-test
.\layout.exe --demo --width 1152 --height 666 --json page.json --svg boxes.svg
Start-Process .\boxes.svg
```

The first command should report twelve passes. The second writes two new files. Existing files are protected, so pick fresh output names each time. The last command opens an interactive SVG in your associated viewer. Hover over a box for its ID, location and size. The sample maps in [examples](examples/) also open directly.

```powershell
.\layout.exe --demo --width 390 --height 960 --svg narrow.svg
.\layout.exe --request .\examples\styled.json --json tree.json
.\layout.exe .\examples\observatory.html --width 768 --height 500 --scroll-y 200 --hit 110 74 --json tablet.json
.\layout.exe --help
```

For your own files, replace the HTML path with a local document. Append `--css .\site.css` for a stylesheet, `--dark` to change the color-scheme media feature or `--print` for print media rules. Print media uses one continuous viewport. The engine accepts `-` for UTF-8 HTML on stdin. With no output paths the snapshot goes to stdout. Warnings and hit results go to stderr. File output is recommended in older PowerShell versions that may re-encode console text.

## Inputs and outputs

- A request contains exactly one of `html` and `tree`. Optional fields are `view`, `css`, `images` and `canvas_fallback`. See [styled.json](examples/styled.json) for the object format. Each element has a lower-case HTML tag, optional ID, attributes and a map of CSS property strings. Element text precedes children. A text leaf only has `text`. Use unique IDs to address elements later.
- The HTML parser and CSS cascade are included so the component works independently. The host supplies local CSS, post-script DOM data and image dimensions. Browser components 1–5 remain separate. No network fetching, external stylesheets, JS execution, GPU or browser installation is required to lay out the inputs. The script-free canvas option chooses fallback children in place of bitmap geometry. Neither setting executes scripts.
- The viewport defaults to 1280 by 720. Width and height range from 1 to 32768. Positive scroll offsets move into the document and clamp at the scroll range. Time in milliseconds must be monotonic on a live page. Time sampling depends on the CSS animation support of the backend. Media type is fixed at creation.
- Boxes carry document-local keys, DOM and layout parents, display and positioning information, margin, border, padding, content rectangles, fragment rectangles and scroll extents. `border_box`, `content_box` and line positions are viewport relative before CSS transforms. `visual` is the axis-aligned bounding rectangle after the 2D transform. A large rectangle may extend beyond a clip. Keys only make sense within one live page.
- Text lines contain text, offsets in the layout text buffer, bounds and baseline. Runs include byte ranges, glyph counts, direction, advance and font size. The snapshot does not contain raster images, font outlines or a complete paint list. The drawing stage will need the corresponding resources. The SVG maps use approximate display typography, dashed baselines and measured outlines. They are diagnostic views.
- The supplied image metadata is used for sizing only. The host retains all real pixel data. Bundled fonts give reproducible measurements for the test pages and cover several scripts, including Bengali, Devanagari, Arabic, Thai and Hebrew. Coverage of other scripts, downloadable fonts, color emoji and OS font fallback is incomplete.

## Use the Rust library

```rust
use browser_layout::{Page, View, DEMO};

fn main() -> Result<(), browser_layout::Error> {
    let mut page = Page::from_html(DEMO, View::new(1152, 666))?;
    let desktop = page.snapshot()?;
    page.resize(390, 960)?;
    page.set_text("title", "A new observation")?;
    let mobile = page.snapshot()?;
    let delta = mobile.changes_since(&desktop);
    println!("{} changed boxes", delta.changed.len());
    Ok(())
}
```

Use `Page::new(&request)` for structured input. The live API also exposes `set_property`, `set_image_size`, `set_view`, `computed`, `query` and `hit_test`. A snapshot triggers pending work. Repeated clean reads reuse the current layout generation. Recreate the page to replace the entire tree or to change the media type. Run each live document on its own layout thread. The CLI uses a 16 MiB stack.

When adding this crate to a future browser workspace, place the following in the **top-level** Cargo manifest, with paths adjusted to the actual folder. Cargo reads patch declarations from the workspace root. The library depends on APIs in the included forks.

```toml
[dependencies]
browser-layout = { path = "browser-layout" }

[patch.crates-io]
stylo = { path = "browser-layout/vendor/stylo" }
blitz-dom = { path = "browser-layout/vendor/blitz-dom" }
stylo_taffy = { path = "browser-layout/vendor/stylo_taffy" }
parley = { path = "browser-layout/vendor/parley" }
taffy = { path = "browser-layout/vendor/taffy" }
```

## Build and verify

For a source build use Rust 1.96 or newer with platform link tools. Tested with Rust 1.100.1. The first build downloads locked crates. Five modified dependencies are included. Keep their directories and the lockfile intact. The prepared Servo build does not invoke a Python generator. Chromium is an optional external test reference only.

```powershell
cargo build --release --locked
cargo test --locked
cargo test --release --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

See [verification results](verification/RESULTS.md) for coverage and reproduction. Read [source notes](SOURCES.md) for provenance, modifications and license files.

## Current boundaries

This is a development component for controlled inputs. The command line limits each input to 4 MiB. The library checks combined markup and CSS size, tree size, nesting and fragment counts. Some limits are checked after parsing. Embedded engines can still consume excessive resources or fail. Use a restricted worker process with resource limits before passing untrusted internet content into a future browser. The current CLI has no process sandbox.

Full browser compatibility remains open. The anchor implementation targets named elements in normal HTML document order, particularly horizontal layouts. It limits dependent positioning to eight passes. Advanced position-try rules, implicit popover anchors, cyclic or unusually deep dependencies and all combinations of transformed, scrolled and vertical frames remain unverified. Single-line input and menu metrics depend on the active font and assumed classic widget chrome. Multi-select list boxes, platform-specific themes, and mixed-direction tab stops need more coverage. Query stabilization and nested subgrid are bounded. Subgrid handles inherited tracks after parent layout and cannot fully propagate every child contribution back into parent track sizing. Shared table borders approximate uniform edges. Conflicting cell borders need more work. Sticky offsets, scroll containers, transforms and clipping require more testing in combination. Intrinsic containment and scrollbar gutters cover a subset of horizontal layouts. Platform themes, page fragmentation, dynamic resources, interactive form widgets and complete animation behavior are outside the verified scope. Unsupported CSS may be silently ignored.

