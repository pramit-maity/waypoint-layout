![Waypoint Page layout · component 06 · 0.5.0 · Styled tree → Measure + place → Boxes and lines](media/route.svg)

[Waypoint Browser](https://github.com/pramit-maity/waypoint-browser)  ·  [Where this fits](https://github.com/pramit-maity/waypoint-browser/tree/v0.5.0/components/browser-layout)  ·  [Source](src/geometry.rs)  ·  [Try it](#try-it)

# Page layout

**Position boxes and wrap text for a viewport.** Resize a window and a paragraph may gain a line. Every box below it can move. Waypoint combines Blitz, Stylo, Taffy and Parley with local passes for containers, anchors and sticky elements to calculate that geometry.

![Box outlines and text geometry from the layout inspector](examples/desktop.svg)

*Box outlines and text geometry from the layout inspector.*

## Try it

From this repository’s root, use Rust 1.100.1 with Cargo and the platform build tools. The first build needs registry access.

```sh
cargo run --locked --bin layout -- --demo --width 1152 --height 666 --json page.json --svg boxes.svg
```

Change the width to 390 and write a second SVG. Look for the first heading that wraps and the first box that moves below it.

Run the library tests with `cargo test --locked --lib`.

## Why Rust here

Structs carry rectangles, runs and hit-test results between passes. Rust’s borrowing rules separate changes to the document from reads of a completed snapshot, which makes geometry easier to inspect and test.

## Limits in 0.5.0

The inspector produces geometry in CSS pixels. Painting happens later. Complex anchor chains, dynamic content and font substitutions can still change the result across engines. The standalone entry point limits input to 4 MiB.

## Read the code

Start with [`src/geometry.rs`](src/geometry.rs) and [`src/passes.rs`](src/passes.rs). The [original component guide](COMPONENT.md) preserves earlier examples and verification notes. Its references to bundled executables and previous version numbers describe the earlier distribution. This repository contains source.

**AI-assisted development** · Waypoint used AI assistance for implementation, integration and documentation. This component is the `v0.5.0` snapshot of the matching folder in the browser repository.

[← Image decoder](https://github.com/pramit-maity/waypoint-image)  ·  [All twelve components](https://github.com/pramit-maity/waypoint-browser#components)  ·  [Paint engine →](https://github.com/pramit-maity/waypoint-paint)
