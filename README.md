![Waypoint Page layout · component 06 · 0.5.0 · Styled tree → Measure + place → Boxes and lines](media/route.svg)

[Waypoint Browser](https://github.com/pramit-maity/waypoint-browser)  ·  [Where this fits](https://github.com/pramit-maity/waypoint-browser/tree/main/components/browser-layout)  ·  [Source](src/geometry.rs)  ·  [Why Rust](#why-rust)  ·  [Try it](#try-it)  ·  [Contribute](CONTRIBUTING.md)  ·  [License](LICENSE)

# Page layout

**Position boxes and wrap text for a viewport.** Resize a window and a paragraph may gain a line. Every box below it can move. Waypoint combines Blitz, Stylo, Taffy and Parley with local passes for containers, anchors and sticky elements to calculate that geometry.

![Box outlines and text geometry from the layout inspector](examples/desktop.svg)

*Box outlines and text geometry from the layout inspector.*

## Why Rust

**When should a resize stop recalculating the page?**

A container query can change a child’s style, which can change the size of its parent. [The layout passes](src/passes.rs) record the measured sizes, run layout again and compare the results. They report a warning if the sizes still change after eight passes.

Rust gives each pass exclusive mutable access while it adjusts the document. The resulting [geometry snapshot](src/geometry.rs) owns the data needed to inspect boxes and lines after the next resize.

### Why it matters

A changing container cannot keep this loop running indefinitely. Two snapshots can be compared to see exactly which boxes moved.

## Try it

From this repository’s root, use Rust 1.100.1 with Cargo and the platform build tools. The first build needs registry access.

```sh
cargo run --locked --bin layout -- --demo --width 1152 --height 666 --json page.json --svg boxes.svg
```

Change the width to 390 and write a second SVG. Look for the first heading that wraps and the first box that moves below it.

Run the library tests with `cargo test --locked --lib`.

## Limits in 0.5.0

The inspector produces geometry in CSS pixels. Painting happens later. Complex anchor chains, dynamic content and font substitutions can still change the result across engines. The standalone entry point limits input to 4 MiB.

## Read the code

Start with [`src/geometry.rs`](src/geometry.rs) and [`src/passes.rs`](src/passes.rs). The [original component guide](COMPONENT.md) preserves earlier examples and verification notes. Its references to bundled executables and previous version numbers describe the earlier distribution. This repository contains source.

## Contributing

Contributions are welcome. Add a responsive fixture at two widths. Include the expected line breaks and box positions, plus any warning from container sizing.

[Contribution guide](CONTRIBUTING.md) · [Report an issue](https://github.com/pramit-maity/waypoint-layout/issues) · [License](LICENSE)

**[Waypoint Community License 1.0](LICENSE)** · You can build, modify, contribute and share original Waypoint code for free with credit. Identify your changes and keep the license. Selling copies or including them in a paid product requires separate written permission. You may only claim authorship of your own work. This is a source-available license. Separate licenses continue to govern third-party material.

See this component in the [Waypoint 0.5.0 source tree](https://github.com/pramit-maity/waypoint-browser/tree/main/components/browser-layout).

[← Image decoder](https://github.com/pramit-maity/waypoint-image)  ·  [All twelve components](https://github.com/pramit-maity/waypoint-browser#components)  ·  [Paint engine →](https://github.com/pramit-maity/waypoint-paint)
