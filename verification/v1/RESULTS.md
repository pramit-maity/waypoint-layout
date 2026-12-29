# Component 6 validation

The release build ran against HeadlessChrome 156.0.8078.79 on Linux x86-64. The suite uses 122 authored local HTML documents at three viewport sizes. It includes targeted component cases and a responsive demo. The results measure these fixtures only. They do not estimate the share of websites rendered correctly, and they do not establish full CSS, Firefox, Safari or Web Platform Tests conformance.

## Five complete comparisons of the final build

| Pass | Chromium setting | Rust document state | Element checks | Line checks |
| --- | --- | --- | ---: | ---: |
| 1 | Ordinary | New at each width | 1,419 / 1,428 | 115 / 118 |
| 2 | Ordinary | Resize from narrow to wide | 1,419 / 1,428 | 115 / 118 |
| 3 | Ordinary | Resize from wide to narrow | 1,419 / 1,428 | 115 / 118 |
| 4 | Scripting disabled | New at each width, canvas fallback | 1,419 / 1,428 | 115 / 118 |
| 5 | Scripting disabled | Wide to narrow, canvas fallback | 1,419 / 1,428 | 115 / 118 |

Each pass has two files in [rechecks](rechecks/). The main 95 documents matched 1,092 / 1,092 element checks and 94 / 94 line checks. The extra 27 documents matched 327 / 336 and 21 / 24. The measurements overlap between passes. Repeated checks are only evidence of repeatability across the tested configurations.

**How a match is counted**

- Screen media at 360 × 640, 768 × 800 and 1366 × 768 CSS pixels with device scale 1. The harness uses local inline markup, no site scripts, browser emulation settings, hidden scrollbars, and Chromium's DOM snapshot protocol. Rust selects corresponding canvas semantics explicitly. Each Chromium measurement reloads the markup. A resize pass keeps the same Rust page for all three widths.
- Each named reference element is one check. Both engines must agree on box presence. When present, all four coordinates of the transformed bounding rectangle must match within 0.5 CSS px. Unnamed and extra anonymous boxes are outside the comparison.
- For designated text pages, reference text fragments on the same line are combined. One check compares horizontal start and width within 1 CSS px. Extra or missing lines fail. The CSV records vertical metrics for inspection. The reference reports ink-related bounds while Rust reports layout line boxes, so text-line Y and height are excluded. Font outlines, pixels and line baseline equality are unscored.
- The harness does not score scripts, scrolling behavior, page loading, timing, memory, accessibility, audio, video, painting or compositing. Separate tests cover selected scrolling, mutation and hit-testing behavior. A passing short example never establishes full feature support.

## Open differences

Each of these four checks failed at each width. See [final-extended.csv](final-extended.csv) for the coordinates.

| Case | Item | Observed difference |
| --- | --- | --- |
| anchor-placement | b | The anchored box remained at the static origin. Chromium placed it at (140, 53). |
| forms | a | The default text input measured 183.97 px wide. Chromium measured 215 px. |
| forms | c | The dropdown measured 106.78 × 21.20 px. Chromium measured 95 × 21 px. |
| text-prewrap | line-0 | The line with a tab measured 6.68 px wider in Rust. |

## Development comparisons

The raw `round1` through `round5` CSVs preserve the original 95 fixtures and thresholds while the implementation changed. The Chromium reference used disabled scripting throughout these five runs.

| Run | Mode | Elements | Lines | Main change since the previous run |
| --- | --- | ---: | ---: | --- |
| 1 | Fresh | 1,017 | 90 | Initial measurements |
| 2 | Resize | 1,060 | 94 | Subgrid tracks, sticky insets, selectors, replaced images, RTL origins, table and ratio fixes |
| 3 | Reverse | 1,074 | 94 | Container rule parsing and units |
| 4 | Fresh | 1,088 | 94 | Collapsed borders and aspect-ratio constraints |
| 5 | Resize | 1,092 | 94 | Match scripting-disabled canvas fallback behavior |

The ordinary canvas control is in `control.csv`. The optimized reverse and resize checks from development are in `release6.csv` and `finalbase.csv`. The extended set was introduced after the fifth run. Its four development measurements, `challenge.csv` to `challenge4.csv`, progressed from 298 / 336 elements and 15 / 24 lines to 327 / 336 and 21 / 24. Improvements covered transform origins on resize, shorthand container declarations, balanced short paragraphs, basic intrinsic size containment, classic gutter reservation and control sizing. Three additional optimized comparisons are stored as `final-*.csv`.

## Automated checks and reproduction

All 28 Rust tests passed on Linux in development and release profiles. They include 22 layout tests, 4 command-line tests and 2 recorded comparison tests. The latter replay the original 1,186 checks and the extended 360 checks. Their regression rules allow improvements to the 12 documented differences and reject new failures or larger errors. A green regression test permits these documented gaps. The command-line self-test passed all 8 checks. Formatting and Clippy passed for the component with warnings denied.

The Windows x86-64 executable and test binaries were cross-compiled with Rust's GNU target. The executable was checked as PE32+ x86-64 and its direct imports were inspected. Windows runtime behavior is unverified. This Linux environment's Wine initialization failed before program startup. Run the packaged self-test on Windows to confirm local behavior.

The Rust tests need no external browser. For a live comparison, set the executable path to a locally installed Chromium build and use fresh output paths. The reference font used for the targeted text pages is Liberation Sans. OS fonts and Chromium versions can change results.

```powershell
$env:LAYOUT_CHROMIUM = "C:\Program Files\Google\Chrome\Application\chrome.exe"
$env:LAYOUT_REFERENCE_DEFAULT = "1"
cargo run --locked --release --example compare -- ordinary.csv resize
cargo run --locked --release --example compare -- extra.csv resize extended
Remove-Item Env:LAYOUT_REFERENCE_DEFAULT
cargo run --locked --release --example compare -- fallback.csv reverse
```

Valid modes are `fresh`, `resize` and `reverse`. The optional final argument `extended` selects the additional 27 documents. The reference runner only loads built-in fixtures and launches an isolated temporary profile. Keep the browser sandbox on for normal desktop use. The local Linux test worker required an isolated CI launch with the Chromium sandbox disabled. This setting is confined to the optional reference harness. Only feed that harness trusted test data.

