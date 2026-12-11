# chartoxus

Headless, Tailwind-free composable SVG charting primitives and high-level charts for Dioxus (Web WASM and Blitz Native), powered by [`chartcore`](https://crates.io/crates/chartcore).

- `#![forbid(unsafe_code)]`
- Zero Tailwind or CSS framework dependency (semantic `data-chart-*`, `data-slot="chart-*"`, and `cx-*` hooks)
- Dual-host Web WASM + Blitz Native (`usvg`) safe: all SVG marks and `<linearGradient><stop>` elements use `style="color: ...;"` paired with `fill`/`stroke`/`stop-color="currentColor"`, childless HTML `PointerOverlay`, and `pointer-events: none` keyboard `<button>` hit targets

## Architecture

1. **Reactive Context**: `ChartContext`, `provide_chart_context`, `use_chart`, `try_use_chart` (non-generic, effect-synced signals with zero render-body writes, and outer-container context adoption for sibling tooltips/legends).
2. **Composable Primitives**:
   - Layout & chrome: `Chart`, `Svg`, `SeriesLinearGradient`, `Grid`, `Axis`, `Rule`
   - Marks: `Bars`, `Spline`, `Area`, `Points`, `Pie`, `Arc`, `RadarGrid`, `RadarSeries`, `Labels`, `CenterLabel`
   - Interaction & overlays: `Highlight`, `PointerOverlay`, `KeyboardHitLayer`, `TooltipAnchor`
3. **High-Level Charts**: `BarChart`, `LineChart`, `AreaChart`, `PieChart`, `RadarChart`, and `RadialChart` (each composed from the primitives above with `below_marks`, `above_marks`, and `tooltip` slots), plus arbitrary multi-mark compositions such as `Bars + Spline + Points` combo charts.

## Quick Example

```rust
use chartoxus::chartcore::{ChartConfig, ChartDatum};
use chartoxus::BarChart;
use dioxus::prelude::*;

#[component]
fn RevenueBar() -> Element {
    let config = ChartConfig::new().with_series("revenue", "Revenue", "var(--chart-1)");
    let data = vec![
        ChartDatum::new("Jan").with_value("revenue", 186.0),
        ChartDatum::new("Feb").with_value("revenue", 305.0),
        ChartDatum::new("Mar").with_value("revenue", 237.0),
    ];

    rsx! {
        BarChart {
            data,
            config: Some(config),
            show_cursor: true,
        }
    }
}
```

## Features

- `serde`: forwards `chartcore/serde` for serializable datasets and configurations.
- `web`: enables `dioxus/web` and `dioxus/launch` for running the interactive `examples/showcase.rs` example on Web WASM.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
