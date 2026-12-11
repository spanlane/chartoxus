#![forbid(unsafe_code)]

//! Standalone interactive showcase for `chartoxus` demonstrating all 6
//! high-level charts (including vertical/negative bar, horizontal bar,
//! MonotoneX line, gradient stacked area, active donut with CenterLabel,
//! Circle radar with dots, partial radial gauge with CenterLabel) plus a
//! Composed `Bar + Line` chart, with light/dark theme switching and live
//! tooltips.
//!
//! Run on Web with:
//! `dx serve --example showcase --web --features web --open false --port 8088`

use chartoxus::chartcore::{
    BarOrientation, ChartConfig, ChartDataset, ChartDatum, CurveKind, PieSort, RadarGridShape,
    chart_series_color_var, format_chart_number,
};
use chartoxus::{
    AreaChart, Axis, AxisPlacement, AxisTickFormat, BarChart, Bars, CenterLabel, Chart, Grid,
    Highlight, KeyboardHitLayer, KeyboardHitTarget, LineChart, PieChart, PointerHitSpec,
    PointerOverlay, Points, RadarChart, RadialChart, Spline, Svg, TooltipAnchor, use_chart,
};
use dioxus::prelude::*;

const SHOWCASE_CSS: &str = r#"
:root {
  --background: #ffffff;
  --foreground: #0f172a;
  --card: #ffffff;
  --muted: #e2e8f0;
  --muted-foreground: #64748b;
  --border: #e2e8f0;
  --chart-1: #2563eb;
  --chart-2: #10b981;
  --chart-3: #f59e0b;
  --chart-4: #8b5cf6;
  --chart-5: #ef4444;
  --color-revenue: var(--chart-1);
  --color-target: var(--chart-3);
  --color-delta: var(--chart-1);
  --color-desktop: var(--chart-1);
  --color-mobile: var(--chart-2);
  --color-chrome: var(--chart-1);
  --color-safari: var(--chart-2);
  --color-firefox: var(--chart-3);
  --color-edge: var(--chart-4);
  --color-alpha: var(--chart-1);
  --color-beta: var(--chart-3);
}

.dark {
  --background: #09090b;
  --foreground: #f8fafc;
  --card: #111114;
  --muted: #27272a;
  --muted-foreground: #94a3b8;
  --border: #27272a;
  --chart-1: #60a5fa;
  --chart-2: #34d399;
  --chart-3: #fbbf24;
  --chart-4: #a78bfa;
  --chart-5: #f87171;
  --color-revenue: var(--chart-1);
  --color-target: var(--chart-3);
  --color-delta: var(--chart-1);
  --color-desktop: var(--chart-1);
  --color-mobile: var(--chart-2);
  --color-chrome: var(--chart-1);
  --color-safari: var(--chart-2);
  --color-firefox: var(--chart-3);
  --color-edge: var(--chart-4);
  --color-alpha: var(--chart-1);
  --color-beta: var(--chart-3);
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  background: var(--background);
  color: var(--foreground);
}

.cx-showcase {
  min-height: 100vh;
  background: var(--background);
  color: var(--foreground);
  padding: 24px;
}

.cx-showcase-header {
  max-width: 1280px;
  margin: 0 auto 24px auto;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  border-bottom: 1px solid var(--border);
  padding-bottom: 16px;
}

.cx-showcase-title {
  margin: 0;
  font-size: 20px;
  font-weight: 700;
}

.cx-showcase-subtitle {
  margin: 4px 0 0 0;
  font-size: 13px;
  color: var(--muted-foreground);
}

.cx-theme-btn {
  appearance: none;
  border: 1px solid var(--border);
  background: var(--card);
  color: var(--foreground);
  border-radius: 6px;
  padding: 8px 14px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.cx-showcase-grid {
  max-width: 1280px;
  margin: 0 auto;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(360px, 1fr));
  gap: 20px;
}

.cx-card {
  border: 1px solid var(--border);
  background: var(--card);
  border-radius: 10px;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cx-card-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
}

.cx-card-desc {
  margin: 0;
  font-size: 12px;
  color: var(--muted-foreground);
}

.cx-chart-stage {
  width: 100%;
  height: 240px;
  position: relative;
}

.cx-tooltip-card {
  min-width: 148px;
  background: var(--card);
  color: var(--foreground);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 8px 10px;
  font-size: 12px;
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.14);
}

.cx-tooltip-label {
  font-weight: 600;
  margin-bottom: 4px;
}

.cx-tooltip-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  line-height: 1.5;
}

.cx-tooltip-series {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--muted-foreground);
}

.cx-tooltip-swatch {
  width: 8px;
  height: 8px;
  border-radius: 2px;
  display: inline-block;
}

.cx-tooltip-value {
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.cx-hit-target:focus-visible {
  outline: 2px solid var(--chart-1);
  outline-offset: 2px;
  border-radius: 4px;
}
"#;

#[component]
fn ShowcaseTooltip() -> Element {
    let ctx = use_chart();
    let Some(idx) = ctx.active_index() else {
        return rsx! {};
    };
    let dataset = ctx.dataset.read();
    let Some(row) = dataset.rows.get(idx) else {
        return rsx! {};
    };
    let config = ctx.config.read();
    let keys = ctx.series_keys();

    let rows: Vec<(String, String, String)> = if row.values.len() == 1 && keys.len() > 1 {
        let (k, v) = &row.values[0];
        let color = chart_series_color_var(&row.label.to_ascii_lowercase(), idx);
        let label = config
            .get(&row.label.to_ascii_lowercase())
            .map(|c| c.label.clone())
            .unwrap_or_else(|| k.clone());
        vec![(label, format_chart_number(*v), color)]
    } else {
        let iter_keys: Vec<String> = if keys.is_empty() {
            row.values.iter().map(|(k, _)| k.clone()).collect()
        } else {
            keys
        };
        iter_keys
            .iter()
            .enumerate()
            .filter_map(|(s_idx, key)| {
                let val = row.try_value_for(key)?;
                let label = config
                    .get(key)
                    .map(|c| c.label.clone())
                    .unwrap_or_else(|| key.clone());
                let color = chart_series_color_var(key, s_idx);
                Some((label, format_chart_number(val), color))
            })
            .collect()
    };

    rsx! {
        div {
            "data-showcase-tooltip": "",
            class: "cx-tooltip-card",
            div { class: "cx-tooltip-label", "{row.label}" }
            for (name, val, color) in rows {
                div {
                    key: "tt-{name}",
                    class: "cx-tooltip-row",
                    span {
                        class: "cx-tooltip-series",
                        span {
                            class: "cx-tooltip-swatch",
                            style: "background: {color};",
                        }
                        "{name}"
                    }
                    span { class: "cx-tooltip-value", "{val}" }
                }
            }
        }
    }
}

#[component]
fn ComboBarLineCardBody() -> Element {
    let ctx = use_chart();
    let band = ctx.category_band_scale(0.2, 0.1);
    let value_scale = ctx.linear_value_scale();
    let layout = *ctx.layout.read();
    let dataset = ctx.dataset.read();

    let mut centers = Vec::new();
    let mut anchors = Vec::new();
    let mut targets = Vec::new();
    for (i, row) in dataset.rows.iter().enumerate() {
        if let Some(cx) = band.center_index(i) {
            let top_val = row
                .try_value_for("revenue")
                .unwrap_or(0.0)
                .max(row.try_value_for("target").unwrap_or(0.0));
            let ay = value_scale.map(top_val);
            centers.push(cx);
            anchors.push((cx, ay));
            targets.push(KeyboardHitTarget {
                datum_index: i,
                series_key: None,
                label: format!(
                    "{}: Revenue {}, Target {}",
                    row.label,
                    format_chart_number(row.value_for("revenue")),
                    format_chart_number(row.value_for("target"))
                ),
                x: (cx - band.bandwidth() * 0.5).max(layout.plot_x),
                y: layout.plot_y,
                width: band.bandwidth().max(8.0),
                height: layout.plot_height.max(1.0),
                anchor_x: cx,
                anchor_y: ay,
            });
        }
    }

    let hit_spec = PointerHitSpec::CartesianBand { centers, anchors };

    rsx! {
        Svg {
            Grid { horizontal: true, vertical: false, stroke_dasharray: Some("3 3".to_owned()) }
            Axis { placement: AxisPlacement::Bottom }
            Axis {
                placement: AxisPlacement::Left,
                format: AxisTickFormat::Prefix("$".to_owned()),
            }
            Highlight { show_line: true, show_band: true }
            Bars { series_keys: Some(vec!["revenue".to_owned()]) }
            Spline {
                series_keys: Some(vec!["target".to_owned()]),
                curve: CurveKind::MonotoneX,
                band_aligned: true,
                show_dots: false,
            }
            Points {
                series_keys: Some(vec!["target".to_owned()]),
                band_aligned: true,
                radius: 4.0,
            }
        }
        PointerOverlay { spec: hit_spec }
        KeyboardHitLayer { targets }
        TooltipAnchor {
            ShowcaseTooltip {}
        }
    }
}

#[component]
pub fn app() -> Element {
    let mut dark_mode = use_signal(|| false);

    let bar_neg_data = vec![
        ChartDatum::new("Jan").with_value("delta", 48.0),
        ChartDatum::new("Feb").with_value("delta", -26.0),
        ChartDatum::new("Mar").with_value("delta", 74.0),
        ChartDatum::new("Apr").with_value("delta", -18.0),
        ChartDatum::new("May").with_value("delta", 92.0),
        ChartDatum::new("Jun").with_value("delta", 61.0),
    ];
    let bar_neg_cfg = ChartConfig::new().with_series("delta", "Net Delta", "var(--chart-1)");

    let bar_h_data = vec![
        ChartDatum::new("North").with_value("revenue", 320.0),
        ChartDatum::new("South").with_value("revenue", 245.0),
        ChartDatum::new("East").with_value("revenue", 410.0),
        ChartDatum::new("West").with_value("revenue", 190.0),
    ];
    let bar_h_cfg = ChartConfig::new().with_series("revenue", "Revenue", "var(--chart-2)");

    let line_data = vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        ChartDatum::new("Mar")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
        ChartDatum::new("Apr")
            .with_value("desktop", 173.0)
            .with_value("mobile", 190.0),
        ChartDatum::new("May")
            .with_value("desktop", 209.0)
            .with_value("mobile", 130.0),
        ChartDatum::new("Jun")
            .with_value("desktop", 264.0)
            .with_value("mobile", 155.0),
    ];
    let line_cfg = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let area_data = line_data.clone();
    let area_cfg = line_cfg.clone();

    let pie_data = vec![
        ChartDatum::new("Chrome").with_value("visitors", 275.0),
        ChartDatum::new("Safari").with_value("visitors", 200.0),
        ChartDatum::new("Firefox").with_value("visitors", 187.0),
        ChartDatum::new("Edge").with_value("visitors", 173.0),
    ];
    let pie_cfg = ChartConfig::new()
        .with_series("chrome", "Chrome", "var(--chart-1)")
        .with_series("safari", "Safari", "var(--chart-2)")
        .with_series("firefox", "Firefox", "var(--chart-3)")
        .with_series("edge", "Edge", "var(--chart-4)");

    let radar_data = vec![
        ChartDatum::new("Speed")
            .with_value("alpha", 92.0)
            .with_value("beta", 78.0),
        ChartDatum::new("Safety")
            .with_value("alpha", 88.0)
            .with_value("beta", 94.0),
        ChartDatum::new("DX")
            .with_value("alpha", 95.0)
            .with_value("beta", 82.0),
        ChartDatum::new("Size")
            .with_value("alpha", 76.0)
            .with_value("beta", 86.0),
        ChartDatum::new("Docs")
            .with_value("alpha", 84.0)
            .with_value("beta", 79.0),
    ];
    let radar_cfg = ChartConfig::new()
        .with_series("alpha", "Alpha", "var(--chart-1)")
        .with_series("beta", "Beta", "var(--chart-3)");

    let radial_data = vec![
        ChartDatum::new("Desktop").with_value("visitors", 1260.0),
        ChartDatum::new("Mobile").with_value("visitors", 570.0),
    ];
    let radial_cfg = ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)");

    let combo_ds = ChartDataset::from_datums(vec![
        ChartDatum::new("Q1")
            .with_value("revenue", 140.0)
            .with_value("target", 125.0),
        ChartDatum::new("Q2")
            .with_value("revenue", 210.0)
            .with_value("target", 180.0),
        ChartDatum::new("Q3")
            .with_value("revenue", 175.0)
            .with_value("target", 195.0),
        ChartDatum::new("Q4")
            .with_value("revenue", 260.0)
            .with_value("target", 230.0),
    ]);
    let combo_cfg = ChartConfig::new()
        .with_series("revenue", "Revenue", "var(--chart-1)")
        .with_series("target", "Target", "var(--chart-3)");

    let root_class = if *dark_mode.read() {
        "cx-showcase dark"
    } else {
        "cx-showcase"
    };
    let toggle_label = if *dark_mode.read() {
        "Switch to Light"
    } else {
        "Switch to Dark"
    };

    rsx! {
        style { {SHOWCASE_CSS} }
        div {
            class: "{root_class}",
            "data-theme": if *dark_mode.read() { "dark" } else { "light" },
            header {
                class: "cx-showcase-header",
                div {
                    h1 { class: "cx-showcase-title", "chartoxus Showcase" }
                    p {
                        class: "cx-showcase-subtitle",
                        "Headless, Tailwind-free SVG charts for Dioxus (Web WASM & Blitz Native)"
                    }
                }
                button {
                    r#type: "button",
                    class: "cx-theme-btn",
                    "data-theme-toggle": "",
                    onclick: move |_| {
                        let next = !*dark_mode.read();
                        dark_mode.set(next);
                    },
                    "{toggle_label}"
                }
            }
            main {
                class: "cx-showcase-grid",
                section {
                    class: "cx-card",
                    "data-showcase-card": "bar-vertical-negative",
                    h2 { class: "cx-card-title", "Vertical & Negative Bar" }
                    p { class: "cx-card-desc", "Diverging positive/negative bars with automatic zero baseline Rule" }
                    div {
                        class: "cx-chart-stage",
                        BarChart {
                            data: bar_neg_data,
                            config: Some(bar_neg_cfg),
                            id: "showcase-bar-neg",
                            initial_dimension: Some((360.0, 240.0)),
                            show_zero_rule: true,
                            show_cursor: true,
                            tooltip: rsx! { ShowcaseTooltip {} },
                        }
                    }
                }
                section {
                    class: "cx-card",
                    "data-showcase-card": "bar-horizontal",
                    h2 { class: "cx-card-title", "Horizontal Bar" }
                    p { class: "cx-card-desc", "Horizontal band orientation with value labels" }
                    div {
                        class: "cx-chart-stage",
                        BarChart {
                            data: bar_h_data,
                            config: Some(bar_h_cfg),
                            id: "showcase-bar-h",
                            initial_dimension: Some((360.0, 240.0)),
                            orientation: BarOrientation::Horizontal,
                            show_cursor: true,
                            show_labels: true,
                            y_tick_format: AxisTickFormat::Prefix("$".to_owned()),
                            tooltip: rsx! { ShowcaseTooltip {} },
                        }
                    }
                }
                section {
                    class: "cx-card",
                    "data-showcase-card": "line-monotone",
                    h2 { class: "cx-card-title", "Line (MonotoneX)" }
                    p { class: "cx-card-desc", "Steffen monotone cubic spline with vertex dots and hover cursor" }
                    div {
                        class: "cx-chart-stage",
                        LineChart {
                            data: line_data,
                            config: Some(line_cfg),
                            id: "showcase-line",
                            initial_dimension: Some((360.0, 240.0)),
                            curve: Some(CurveKind::MonotoneX),
                            show_dots: true,
                            show_cursor: true,
                            tooltip: rsx! { ShowcaseTooltip {} },
                        }
                    }
                }
                section {
                    class: "cx-card",
                    "data-showcase-card": "area-gradient-stacked",
                    h2 { class: "cx-card-title", "Area (Gradient Stacked)" }
                    p { class: "cx-card-desc", "Stacked areas with Blitz-safe currentColor linear gradients" }
                    div {
                        class: "cx-chart-stage",
                        AreaChart {
                            data: area_data,
                            config: Some(area_cfg),
                            id: "showcase-area",
                            initial_dimension: Some((360.0, 240.0)),
                            stacked: true,
                            gradient: true,
                            show_cursor: true,
                            tooltip: rsx! { ShowcaseTooltip {} },
                        }
                    }
                }
                section {
                    class: "cx-card",
                    "data-showcase-card": "pie-donut-active",
                    h2 { class: "cx-card-title", "Donut Pie (Active Slice + CenterLabel)" }
                    p { class: "cx-card-desc", "Interactive active-radius expansion with CenterLabel in above_marks" }
                    div {
                        class: "cx-chart-stage",
                        PieChart {
                            data: pie_data,
                            config: Some(pie_cfg),
                            id: "showcase-pie",
                            initial_dimension: Some((360.0, 240.0)),
                            value_key: "visitors",
                            inner_radius: 54.0,
                            outer_radius: 92.0,
                            pad_angle: 2.0,
                            corner_radius: 4.0,
                            sort: PieSort::Descending,
                            active_outer_radius_offset: 8.0,
                            show_labels: false,
                            above_marks: rsx! {
                                CenterLabel {
                                    title: "835",
                                    subtitle: "Visitors",
                                }
                            },
                            tooltip: rsx! { ShowcaseTooltip {} },
                        }
                    }
                }
                section {
                    class: "cx-card",
                    "data-showcase-card": "radar-circle-dots",
                    h2 { class: "cx-card-title", "Radar (Circle Grid + Dots)" }
                    p { class: "cx-card-desc", "Concentric circle grid with multi-series polygons and vertex dots" }
                    div {
                        class: "cx-chart-stage",
                        RadarChart {
                            data: radar_data,
                            config: Some(radar_cfg),
                            id: "showcase-radar",
                            initial_dimension: Some((360.0, 240.0)),
                            grid_levels: 4,
                            grid_shape: RadarGridShape::Circle,
                            show_dots: true,
                            tooltip: rsx! { ShowcaseTooltip {} },
                        }
                    }
                }
                section {
                    class: "cx-card",
                    "data-showcase-card": "radial-gauge",
                    h2 { class: "cx-card-title", "Partial Radial Gauge" }
                    p { class: "cx-card-desc", "Stacked semicircle (-90..90 deg) gauge with CenterLabel" }
                    div {
                        class: "cx-chart-stage",
                        RadialChart {
                            data: radial_data,
                            config: Some(radial_cfg),
                            id: "showcase-radial",
                            initial_dimension: Some((360.0, 240.0)),
                            value_key: "visitors",
                            max_value: Some(2000.0),
                            inner_radius: 62.0,
                            outer_radius: 98.0,
                            start_angle: -90.0,
                            end_angle: 90.0,
                            show_track: true,
                            stacked: true,
                            hit_track: false,
                            above_marks: rsx! {
                                CenterLabel {
                                    title: "1,830",
                                    subtitle: "Visitors",
                                }
                            },
                            tooltip: rsx! { ShowcaseTooltip {} },
                        }
                    }
                }
                section {
                    class: "cx-card",
                    "data-showcase-card": "combo-bar-line",
                    h2 { class: "cx-card-title", "Composed Bar + Line Combo" }
                    p { class: "cx-card-desc", "Single Chart + Svg combining Bars, band-aligned Spline, and Points" }
                    div {
                        class: "cx-chart-stage",
                        Chart {
                            dataset: Some(combo_ds),
                            config: Some(combo_cfg),
                            id: Some("showcase-combo".to_owned()),
                            initial_dimension: (360.0, 240.0),
                            ComboBarLineCardBody {}
                        }
                    }
                }
            }
        }
    }
}

#[cfg(all(target_arch = "wasm32", feature = "web"))]
fn main() {
    dioxus::launch(app);
}

#[cfg(not(all(target_arch = "wasm32", feature = "web")))]
fn main() {
    let mut vdom = VirtualDom::new(app);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    println!("chartoxus showcase SSR rendered {} bytes", html.len());
}
