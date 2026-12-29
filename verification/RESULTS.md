# Component 6 · Layout 0.2.0 test results

All 12 failures reproduced in 0.1.0 now pass. The 122 original pages and the browser measurement harness are unchanged. The new suite adds 24 pages. Each of five release runs passed 1,768 checks across 146 pages measured at 360 × 640, 768 × 800 and 1366 × 768 CSS pixels. Repeated runs exercise the same pages.

## Previously failing measurements

Every row below failed at all three viewport sizes. The [12 individual records](fixed-checks.csv) compare the [reproduced 0.1.0 results](v1/reproduced.csv) with [0.2.0](rechecks-v2/ordinary-resize-extended.csv). Values are in CSS pixels.

| Measurement | v1 | v2 | Chromium |
| --- | ---: | ---: | ---: |
| Named anchor, position of b | (0, 0) | (140, 53) | (140, 53) |
| Input a, width | 183.9688 | 215 | 215 |
| Select c, width × height | 106.7812 × 21.2031 | 95 × 21 | 95 × 21 |
| First pre-wrap line, width | 116.9453 | 110.2656 | 110.2656 |

Anchor positioning now uses the resolved anchor box. Control sizing uses font metrics and option measurements. Text layout accounts for the distance to the next tab stop, including after an edit to `tab-size`.

## Release comparisons

The reference was HeadlessChrome 156.0.8078.79 on Linux x86-64. All 15 [CSV reports](rechecks-v2/) have the same reference values as their respective baselines. In each run the 95 main documents contributed 1,092 elements and 94 text lines. The 27 extended documents contributed 336 elements and 24 lines. The 24 additional documents contributed 189 elements and 33 lines.

| Reference configuration | Rust page lifetime | Element checks | Text line checks |
| --- | --- | ---: | ---: |
| Default | Fresh at every size | 1,617 / 1,617 | 151 / 151 |
| Default | Narrow to wide | 1,617 / 1,617 | 151 / 151 |
| Default | Wide to narrow | 1,617 / 1,617 | 151 / 151 |
| Scripting disabled, canvas fallback | Fresh at every size | 1,617 / 1,617 | 151 / 151 |
| Scripting disabled, canvas fallback | Wide to narrow | 1,617 / 1,617 | 151 / 151 |

The comparator checks each marked element's x, y, width and height with a 0.5 CSS pixel tolerance. Both engines must agree if a box is absent. For text fixtures it combines fragments on each line, checks the line count, and compares x and width within 1 CSS pixel. Vertical text metrics appear in the CSV for inspection but do not affect the score. The tolerances are unchanged. These focused checks do not measure full CSS conformance, pixel rendering or real-site compatibility. See [current limitations](../README.md#current-boundaries).

## Other checks and reproduction

- All 37 tests passed in both [debug](native-debug-tests.txt) and [release](native-release-tests.txt) builds on Linux. The release CLI passed its 12 built-in checks. Formatting and Clippy with warnings treated as errors passed.
- The bundled [Windows executable](../layout.exe) and test binaries cross-compiled for x86_64-pc-windows-gnu. Windows execution remains unverified. See the [checksum](windows-sha256.txt) and [imports](windows-imports.txt).
- The [v1 report](v1/RESULTS.md) and [early variations run](variations-first-run.csv) document earlier failures. The Rust regression tests read recorded coordinates and require every case to pass, regardless of historical pass flags.

From the extracted project folder run `cargo test --locked` for the offline comparison logic once dependencies have been downloaded. To compare against a local Chromium installation, set `LAYOUT_CHROMIUM` to its executable path. Keep its sandbox enabled on desktop. The isolated test environment used a separate sandbox override for local static fixtures only.

```powershell
$env:LAYOUT_REFERENCE_DEFAULT = '1'
cargo run --release --locked --example compare -- result.csv resize extended
```

The last two arguments can be `fresh`, `resize` or `reverse` and `main`, `extended` or `variations`. Use a different output filename for each run. For the two fallback runs, remove the environment variable with `Remove-Item Env:LAYOUT_REFERENCE_DEFAULT` and use `fresh` and `reverse`. On Windows, run `.\layout.exe --self-test` for a quick local check without Cargo or Chromium.
