# Source and licensing notes

The component, CLI, inspector, build adapter and test harness use Rust. HTML, CSS, SVG, fonts, JSON and CSV are resource or test data. Windows uses the Rust standard library, a platform linker and standard OS runtime libraries. The Windows binary's import list is in [windows-imports.txt](verification/windows-imports.txt). Chromium is a separate comparison tool. It is never called by the layout library or CLI.

## Included forks

Each directory under `vendor` is a source snapshot with local changes. For each crate the link gives its unmodified upstream package. The included code keeps upstream notices. Reapply these changes and run the comparison harness before updating any of the five pins.

| Crate | Included changes | Terms |
| --- | --- | --- |
| [Stylo 0.26.0](https://crates.io/crates/stylo/0.26.0) | Servo-only Rust build adapter with generated properties, container parsing and units, shorthand expansion, and two extra declaration mappings | [MPL 2.0](vendor/stylo/LICENSE) |
| [Blitz DOM 0.3.0-beta.8](https://crates.io/crates/blitz-dom/0.3.0-beta.8) | Preferences, container measurements, table sizing, image and canvas geometry, transform invalidation, balanced lines, form measurements, tab layout invalidation, anchor accessors and preferences | [MIT](vendor/blitz-dom/LICENSE-MIT) or [Apache 2.0](vendor/blitz-dom/LICENSE-APACHE), plus individual file notices |
| [stylo_taffy 0.3.0-beta.8](https://crates.io/crates/stylo_taffy/0.3.0-beta.8) | Share collapsed borders in both conversion paths and defer anchor expressions to the positioning pass | MIT, Apache 2.0 or MPL 2.0 |
| [Taffy 0.17.0](https://crates.io/crates/taffy/0.17.0) | Clamp explicit block sizes before deriving the other axis via the preferred aspect ratio | [MIT](vendor/taffy/LICENSE) |
| [Parley 0.14.0](https://crates.io/crates/parley/0.14.0) | Tab stops during intrinsic measurement, line breaking, alignment and glyph-run spacing | [MIT](vendor/parley/LICENSE-MIT) or [Apache 2.0](vendor/parley/LICENSE-APACHE) |

The input measurement formula was informed by [Blink layout code](https://chromium.googlesource.com/chromium/src/+/3b57c0aaa01b5318ac3b44561620779cfe44a378/third_party/blink/renderer/core/layout/layout_box.cc) and independent Chromium measurements. The packaged implementation uses Rust with Skrifa for font data and Parley for text. No Blink binary or C++ source is included.

Upstream Stylo normally runs a generator that uses Python. The prepared snapshot includes its generated Rust declarations and property reference, produced initially from that version. The packaged Rust build script copies those files. Regenerating them after changing upstream property definitions requires preparing a new snapshot. Gecko support is disabled. Some unused upstream Rust modules and examples remain for context.

The UA stylesheet derived from Mozilla carries its own MPL notice. The Blitz assets include the Mozilla bullet font. The adjusted sources are included in the archive. MPL-covered files remain under MPL 2.0. For other MPL dependencies, the [third-party index](notices/THIRD-PARTY.txt) lists the exact registry source archives. That index also covers the dependency versions used by the Rust test harness. The Windows normal and build dependency list is in [windows-crates.txt](verification/windows-crates.txt).

The fixed font collection uses Liberation and Noto files. Their [Liberation notice](fonts/LICENSE-Liberation.txt) and [Noto notice](fonts/LICENSE-Noto.txt) are included. Rust standard library license information and MinGW-w64 notices are under `notices`. Cargo's source checksums and full dependency resolution are in `Cargo.lock`. A prepared executable is provided for Windows x86-64 only.

