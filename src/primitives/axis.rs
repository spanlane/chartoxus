//! `<Axis>` SVG axis primitive with tick culling, edge clamping, and
//! structural [`AxisTickFormat`].

use chartcore::{
    BarOrientation, TextAnchor, compute_x_tick_placements_for_positions,
    compute_x_tick_placements_oriented, format_chart_number, format_compact_number,
    format_utc_timestamp,
};
use dioxus::prelude::*;

use crate::context::use_chart;

/// Side of the cartesian plot area on which an [`Axis`] is rendered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AxisPlacement {
    /// Bottom edge of the plot area.
    #[default]
    Bottom,
    /// Top edge of the plot area.
    Top,
    /// Left edge of the plot area.
    Left,
    /// Right edge of the plot area.
    Right,
}

impl AxisPlacement {
    #[must_use]
    const fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Structural tick label formatter for numeric/time axes (implements
/// `PartialEq` for Dioxus prop diffing).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AxisTickFormat {
    /// Standard thousands-grouped number (`1,000`).
    #[default]
    Number,
    /// Compact SI notation (`1K`, `1.2M`).
    Compact,
    /// Percentage formatting (`0.5` -> `"50%"`).
    Percent,
    /// Static prefix prepended to [`format_chart_number`] (for example, `"$"`).
    Prefix(String),
    /// Static suffix appended to [`format_chart_number`] (for example, `" ms"`).
    Suffix(String),
    /// UTC epoch milliseconds formatted with a calendar span in milliseconds.
    UtcSpan(i64),
}

/// Formats a numeric tick value according to `format`.
#[must_use]
pub fn format_axis_tick(value: f64, format: &AxisTickFormat) -> String {
    match format {
        AxisTickFormat::Number => format_chart_number(value),
        AxisTickFormat::Compact => format_compact_number(value),
        AxisTickFormat::Percent => format!("{}%", format_chart_number(value * 100.0)),
        AxisTickFormat::Prefix(prefix) => format!("{prefix}{}", format_chart_number(value)),
        AxisTickFormat::Suffix(suffix) => format!("{}{suffix}", format_chart_number(value)),
        AxisTickFormat::UtcSpan(span_ms) => {
            format_utc_timestamp(value.round() as i64, *span_ms, false)
        }
    }
}

/// Properties for [`Axis`].
#[derive(Props, Clone, PartialEq)]
pub struct AxisProps {
    /// Which edge of the plot area this axis attaches to (default `Bottom`).
    #[props(default)]
    pub placement: AxisPlacement,
    /// Tick label formatting strategy for numeric/time axes.
    #[props(default)]
    pub format: AxisTickFormat,
    /// Optional override for the target number of numeric ticks.
    #[props(default)]
    pub tick_count: Option<usize>,
    /// Minimum horizontal pixel spacing between visible X-axis ticks (default `56.0`).
    #[props(default = 56.0)]
    pub min_tick_spacing: f64,
    /// When `true`, anchors the first horizontal tick to `text-anchor="start"`
    /// and the last horizontal tick to `text-anchor="end"` so edge labels stay
    /// inside the plot bounds.
    #[props(default = true)]
    pub edge_clamp: bool,
    /// Renders the axis baseline rule when `true`.
    #[props(default)]
    pub show_line: bool,
    /// Renders short tick marks perpendicular to the axis baseline when `true`.
    #[props(default)]
    pub show_ticks: bool,
    /// Additional CSS classes appended to `"cx-axis"`.
    #[props(default, into)]
    pub class: Option<String>,
}

struct RenderedTick {
    key: String,
    x: f64,
    y: f64,
    tick_x1: f64,
    tick_y1: f64,
    tick_x2: f64,
    tick_y2: f64,
    anchor: TextAnchor,
    dominant_baseline: &'static str,
    label: String,
}

/// SVG axis primitive rendering ticks, optional rule/tick lines, and
/// edge-clamped labels using `style="color: ..."` + `currentColor`.
#[component]
pub fn Axis(props: AxisProps) -> Element {
    let ctx = use_chart();
    let layout = *ctx.layout.read();
    let orientation = *ctx.orientation.read();
    let value_scale = ctx.linear_value_scale();
    let band_scale = ctx.category_band_scale(0.2, 0.1);
    let labels = ctx.category_labels();

    let numeric_ticks: Vec<f64> = match props.tick_count {
        Some(count) => value_scale.ticks(count),
        None => ctx.value_ticks.read().clone(),
    };

    let plot_x = layout.plot_x;
    let plot_y = layout.plot_y;
    let plot_x_end = plot_x + layout.plot_width;
    let plot_y_end = plot_y + layout.plot_height;

    let is_horizontal_axis = matches!(props.placement, AxisPlacement::Bottom | AxisPlacement::Top);
    let is_category_axis = match orientation {
        BarOrientation::Vertical => is_horizontal_axis,
        BarOrientation::Horizontal => !is_horizontal_axis,
    };

    let (line_x1, line_y1, line_x2, line_y2) = match props.placement {
        AxisPlacement::Bottom => (plot_x, plot_y_end, plot_x_end, plot_y_end),
        AxisPlacement::Top => (plot_x, plot_y, plot_x_end, plot_y),
        AxisPlacement::Left => (plot_x, plot_y, plot_x, plot_y_end),
        AxisPlacement::Right => (plot_x_end, plot_y, plot_x_end, plot_y_end),
    };

    let mut rendered: Vec<RenderedTick> = Vec::new();

    if is_horizontal_axis {
        let baseline_y = match props.placement {
            AxisPlacement::Bottom => plot_y_end,
            AxisPlacement::Top => plot_y,
            _ => plot_y_end,
        };
        let (tick_dy, text_y, dom_baseline) = match props.placement {
            AxisPlacement::Bottom => (4.0, plot_y_end + 16.0, "auto"),
            AxisPlacement::Top => (-4.0, plot_y - 8.0, "auto"),
            _ => (4.0, plot_y_end + 16.0, "auto"),
        };

        if is_category_axis {
            let reversed = *ctx.reversed.read();
            let positions: Vec<f64> = (0..labels.len())
                .filter_map(|idx| band_scale.center_index(idx))
                .collect();
            let placements = if positions.len() == labels.len() {
                compute_x_tick_placements_for_positions(
                    &positions,
                    layout.plot_width,
                    props.min_tick_spacing,
                    props.edge_clamp,
                )
            } else {
                compute_x_tick_placements_oriented(
                    labels.len(),
                    layout.plot_width,
                    props.min_tick_spacing,
                    props.edge_clamp,
                    reversed,
                )
            };
            for p in placements {
                if let Some(x) = band_scale.center_index(p.index)
                    && x.is_finite()
                {
                    let label = labels.get(p.index).cloned().unwrap_or_default();
                    rendered.push(RenderedTick {
                        key: format!("cat-{}", p.index),
                        x,
                        y: text_y,
                        tick_x1: x,
                        tick_y1: baseline_y,
                        tick_x2: x,
                        tick_y2: baseline_y + tick_dy,
                        anchor: p.anchor,
                        dominant_baseline: dom_baseline,
                        label,
                    });
                }
            }
        } else {
            let positions: Vec<f64> = numeric_ticks
                .iter()
                .map(|&val| value_scale.map(val))
                .collect();
            let placements = compute_x_tick_placements_for_positions(
                &positions,
                layout.plot_width,
                props.min_tick_spacing,
                props.edge_clamp,
            );
            for p in placements {
                if let Some(&val) = numeric_ticks.get(p.index) {
                    let x = value_scale.map(val);
                    if x.is_finite() {
                        rendered.push(RenderedTick {
                            key: format!("val-{}", p.index),
                            x,
                            y: text_y,
                            tick_x1: x,
                            tick_y1: baseline_y,
                            tick_x2: x,
                            tick_y2: baseline_y + tick_dy,
                            anchor: p.anchor,
                            dominant_baseline: dom_baseline,
                            label: format_axis_tick(val, &props.format),
                        });
                    }
                }
            }
        }
    } else {
        let baseline_x = match props.placement {
            AxisPlacement::Left => plot_x,
            AxisPlacement::Right => plot_x_end,
            _ => plot_x,
        };
        let (tick_dx, text_x, anchor) = match props.placement {
            AxisPlacement::Left => (-4.0, plot_x - 8.0, TextAnchor::End),
            AxisPlacement::Right => (4.0, plot_x_end + 8.0, TextAnchor::Start),
            _ => (-4.0, plot_x - 8.0, TextAnchor::End),
        };

        if is_category_axis {
            for (idx, label) in labels.iter().enumerate() {
                if let Some(y) = band_scale.center_index(idx)
                    && y.is_finite()
                {
                    rendered.push(RenderedTick {
                        key: format!("cat-{idx}"),
                        x: text_x,
                        y,
                        tick_x1: baseline_x,
                        tick_y1: y,
                        tick_x2: baseline_x + tick_dx,
                        tick_y2: y,
                        anchor,
                        dominant_baseline: "central",
                        label: label.clone(),
                    });
                }
            }
        } else {
            for (idx, &val) in numeric_ticks.iter().enumerate() {
                let y = value_scale.map(val);
                if y.is_finite() {
                    rendered.push(RenderedTick {
                        key: format!("val-{idx}"),
                        x: text_x,
                        y,
                        tick_x1: baseline_x,
                        tick_y1: y,
                        tick_x2: baseline_x + tick_dx,
                        tick_y2: y,
                        anchor,
                        dominant_baseline: "central",
                        label: format_axis_tick(val, &props.format),
                    });
                }
            }
        }
    }

    let axis_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-axis {extra}"),
        _ => "cx-axis".to_owned(),
    };
    let placement_attr = props.placement.as_str();

    rsx! {
        g {
            "data-chart-axis": "{placement_attr}",
            class: "{axis_class}",
            style: "color: var(--muted-foreground, #6b7280);",
            if props.show_line {
                line {
                    "data-chart-axis-line": "",
                    x1: "{line_x1:.2}",
                    y1: "{line_y1:.2}",
                    x2: "{line_x2:.2}",
                    y2: "{line_y2:.2}",
                    stroke: "currentColor",
                    stroke_width: "1",
                }
            }
            for tick in rendered {
                g {
                    key: "tick-{tick.key}",
                    if props.show_ticks {
                        line {
                            "data-chart-axis-tick": "",
                            x1: "{tick.tick_x1:.2}",
                            y1: "{tick.tick_y1:.2}",
                            x2: "{tick.tick_x2:.2}",
                            y2: "{tick.tick_y2:.2}",
                            stroke: "currentColor",
                            stroke_width: "1",
                        }
                    }
                    text {
                        "data-chart-axis-label": "",
                        x: "{tick.x:.2}",
                        y: "{tick.y:.2}",
                        fill: "currentColor",
                        font_size: "11",
                        text_anchor: "{tick.anchor.as_svg_attr()}",
                        dominant_baseline: "{tick.dominant_baseline}",
                        "{tick.label}"
                    }
                }
            }
        }
    }
}
