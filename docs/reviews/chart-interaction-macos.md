# Make chart rendering, scrolling, and symbol transitions smoother on macOS

This branch builds on `v0.6.0-rc.48` (`bb7fc84217c94df71bb614dfb7501ee81ed2b843`) after profiling and reproducing chart roughness, color shimmering, and stepped scrolling on an Apple M5 Mac (Metal 4, `2560 × 1664` Liquid Retina display running at `1470 × 956` logical @ `2.0×` backing scale, `60 Hz`). [Tested release](https://github.com/degenview/degenview/releases/tag/v0.6.0-rc.48)

## Root causes identified on the Mac

| Symptom | Root cause |
| --- | --- |
| Dense candle red/teal shimmering and 1 px neon stripes during pan, zoom, or resize | 1. On `2×` Retina (`ppp = 2.0`), minimum wicks and bodies are `wick_px = 2` physical pixels (`1.0 pt`), yet `candles()` only merged bars with identical 1-pixel `wick_column`, letting adjacent `2 px` columns half-overlap by `1 px` and moiré under macOS WindowServer's `2940 → 2560` downsampling.<br>2. `Candle::absorb` discarded `first_open` and copied the last bar's `CandleLook`, so one minor pullback at the end of a rising bucket flipped the entire merged column bright red.<br>3. `paint_candle` rounded pixel-snapped bodies by `0.5 pt` (notching corners next to `0.0`-radius wicks) and stroked an identical-color feathered `rect_stroke` over solid `rect_filled` bodies, double-blending the outer 1 px fringe (`2α − α²`).<br>4. `ohlc_bars` and `columns` drew every bar without physical-column decimation. |
| Jagged diagonal area/band edges and 1-frame input lag on Metal | `NativeOptions` started with `multisampling: 0` (leaving `Shape::Mesh` fills in `Area`, `HlcArea`, `Baseline`, `Bollinger`, and drawing bands without anti-aliasing), and `GraphicsPrefs::default()` overrode `eframe`'s `SurfaceConfig::LOW_LATENCY` with a 2-frame queue (`FrameQueue::Two`), adding a full `16.7 ms` frame of input latency at `60 Hz`. |
| Stepped zoom, anchor wobble, mid-swipe pan↔zoom glitches, and dead `Shift + wheel` | 1. `slot_width`, `visible_window_of`, `zoom_at`, and time-axis drag quantized `HorizontalViewport::visible` to an integer `usize`, freezing slow zooms across multiple frames and shifting pointer anchors by up to `±0.5` bars.<br>2. Horizontal scrolling read `input.smooth_scroll_delta` instead of raw `Event::MouseWheel`, dropping `Shift + vertical wheel` (`delta.x == 0`) and allowing diagonal finger jitter (`|dy| ≥ |dx|`) mid-swipe to fire vertical zoom. |
| Unexplained blank flash on cold symbol or timeframe switch | `ChartCard::body` discarded `loading: bool` (`let _ = loading;`), leaving an empty plot indistinguishable from a completed empty response while network data was in flight. |

## Implemented changes

### 1. Apple Silicon Metal presentation and anti-aliasing (`src/graphics/`, `src/lib.rs`, `src/ui/window/corners.rs`)

- Default `FrameQueue` to `FrameQueue::One` (`SurfaceConfig::LOW_LATENCY`, 1 frame in flight) to keep pointer drag and trackpad scroll immediate at `60 Hz`, while preserving `"Smoother"` (`FrameQueue::Two`) in `Settings ▸ Graphics`.
- Enable `4×` hardware MSAA (`graphics::msaa_samples`, resolved in Apple Silicon tile memory) on macOS Metal alongside sRGB `dithering: true`, hardware-antialiasing all un-feathered `Shape::Mesh` fills (`Area`, `HlcArea`, `Baseline`, `Bollinger`, drawing channels) and keeping custom callback pipelines (`corners::ErasePass`) matched in sample count.

### 2. Artifact-free dense series and crisp candle geometry (`src/ui/chart/series.rs`, `src/ui/chart/card/paint.rs`)

- Merge dense candle columns whenever their snapped `wick_px` physical spans overlap (`|column - open_column| < wick_px`), preventing `1 px` half-overlapping red/teal stripes on `2×` Retina and keeping merged columns bounded to `WICK_WIDTH`.
- Preserve `[first_open, max_high, min_low, last_close]` across merged candle, OHLC-bar, column, and volume buckets, deriving aggregate `CandleLook` / bar polarity against the bucket's preceding close (or `first_open`) while leaving single unmerged bars, `barcolor()` recolors, and synthetic bricks untouched.
- Draw pixel-snapped candle bodies with `0.0` corner radius (matching wicks and `ui::drawing::layer::draw`) and omit redundant `rect_stroke` passes when a solid body's border shares the exact same color.
- Add physical-column merging to `ohlc_bars` and `columns`, and prevent 1-pixel overlap plus align net direction coloring in `draw_volume`.

### 3. Continuous sub-bar zoom and responsive trackpad scrolling (`src/model/chart/canvas/mod.rs`, `src/model/chart/viewport/mod.rs`, `src/ui/chart/card/view.rs`, `src/ui/chart/card/navigation/`)

- Add `canvas::visible_window_span` and `HorizontalViewport::zoom_span_at`, feeding the unrounded `visible_span: f64` through `Framing`, `slot_width`, wheel zoom, pinch zoom, and time-axis drag while keeping `HorizontalViewport::visible` rounded and synchronized for saved layouts, buttons, snapshots, and linked charts.
- Resolve `Event::MouseWheel` directly via `wheel::actions` without `smooth_scroll_delta` lag, translate `Shift + vertical wheel` into horizontal panning, and lock active `TouchPhase::Start`…`End` two-finger trackpad gestures to horizontal pan or vertical zoom across diagonal finger jitter.

### 4. In-plot pending state on cold market loads (`src/ui/chart/card/body.rs`)

- Thread `loading: bool` through `BodyArgs` into `ChartCard::paint_placeholder` and render the localized `kit::loading::message(ui, self.below_header(rect), tr!("Loading…"))` indicator whenever `candles` is empty, no provider error is present, and no replay-gap note overrides it—while leaving completed empty responses blank and background refreshes over loaded candles uninterrupted.

## Regression coverage

- `ui::chart::series::tests`: `2×` Retina non-overlapping dense columns across zoom phases, mixed-direction aggregate OHLC polarity, single-pass solid vs distinct-border vs hollow candle shapes, and bounded shape counts for `Candles`, `Bars`, and `Columns`.
- `ui::chart::card::navigation::wheel::tests` & `navigation_tests`: frame-by-frame continuous sub-bar zoom without `slot_width` stalls or pointer-anchor drift, `Shift + wheel` horizontal panning, and `TouchPhase` trackpad axis locking across diagonal jitter.
- `ui::chart::card::body::tests`: distinct rendering for pending `loading`, completed empty responses, provider errors, and background refreshes over existing candles.
- `graphics::tests` & `graphics::prefs::tests`: `LOW_LATENCY` default surface config and macOS Metal `4×` MSAA selection.
