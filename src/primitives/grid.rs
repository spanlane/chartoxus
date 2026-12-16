//! `<Grid>` SVG gridlines primitive.

use chartcore::BarOrientation;
use dioxus::prelude::*;

use crate::context::use_chart;

/// Properties for [`Grid`].
#[derive(Props, Clone, PartialEq)]
pub struct GridProps {
    /// Draws horizontal gridlines across the plot area (default `true`).
    #[props(default = true)]
    pub horizontal: bool,
    /// Draws vertical gridlines across the plot area (default `false`).
    #[props(default)]
    pub vertical: bool,
    /// Optional SVG `stroke-dasharray` pattern (for example, `"3 3"`).
    #[props(default, into)]
    pub stroke_dasharray: Option<String>,
    /// Gridline stroke opacity in `[0.0, 1.0]` (default `0.5`).
    #[props(default = 0.5)]
    pub stroke_opacity: f64,
    /// Additional CSS classes appended to `"cx-grid"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// SVG gridlines primitive aligned with [`ChartContext`](crate::context::ChartContext)
/// ticks and category bands.
#[component]
pub fn Grid(props: GridProps) -> Element {
    let ctx = use_chart();
    let layout = *ctx.layout.read();
    let orientation = *ctx.orientation.read();
    let ticks = ctx.value_ticks.read().clone();
    let value_scale = ctx.linear_value_scale();
    let (band_pad_inner, band_pad_outer) = *ctx.band_padding.read();
    let band_scale = ctx.category_band_scale(band_pad_inner, band_pad_outer);

    let plot_x = layout.plot_x;
    let plot_y = layout.plot_y;
    let plot_x_end = plot_x + layout.plot_width;
    let plot_y_end = plot_y + layout.plot_height;

    let grid_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-grid {extra}"),
        _ => "cx-grid".to_owned(),
    };
    let dash = props.stroke_dasharray.clone().unwrap_or_default();
    let stroke_opacity = if props.stroke_opacity.is_finite() {
        props.stroke_opacity.clamp(0.0, 1.0)
    } else {
        0.5
    };

    let h_positions: Vec<f64> = if props.horizontal {
        match orientation {
            BarOrientation::Vertical => ticks
                .iter()
                .map(|&v| value_scale.map(v))
                .filter(|y| y.is_finite())
                .collect(),
            BarOrientation::Horizontal => (0..band_scale.len())
                .filter_map(|i| band_scale.center_index(i))
                .filter(|y| y.is_finite())
                .collect(),
        }
    } else {
        Vec::new()
    };

    let v_positions: Vec<f64> = if props.vertical {
        match orientation {
            BarOrientation::Vertical => (0..band_scale.len())
                .filter_map(|i| band_scale.center_index(i))
                .filter(|x| x.is_finite())
                .collect(),
            BarOrientation::Horizontal => ticks
                .iter()
                .map(|&v| value_scale.map(v))
                .filter(|x| x.is_finite())
                .collect(),
        }
    } else {
        Vec::new()
    };

    rsx! {
        g {
            "data-chart-grid": "",
            class: "{grid_class}",
            style: "color: var(--border, #e5e7eb);",
            for (idx, y) in h_positions.iter().enumerate() {
                line {
                    key: "grid-h-{idx}",
                    "data-chart-grid-line": "horizontal",
                    x1: "{plot_x:.2}",
                    y1: "{y:.2}",
                    x2: "{plot_x_end:.2}",
                    y2: "{y:.2}",
                    stroke: "currentColor",
                    stroke_width: "1",
                    stroke_opacity: "{stroke_opacity}",
                    stroke_dasharray: if !dash.is_empty() { "{dash}" },
                }
            }
            for (idx, x) in v_positions.iter().enumerate() {
                line {
                    key: "grid-v-{idx}",
                    "data-chart-grid-line": "vertical",
                    x1: "{x:.2}",
                    y1: "{plot_y:.2}",
                    x2: "{x:.2}",
                    y2: "{plot_y_end:.2}",
                    stroke: "currentColor",
                    stroke_width: "1",
                    stroke_opacity: "{stroke_opacity}",
                    stroke_dasharray: if !dash.is_empty() { "{dash}" },
                }
            }
        }
    }
}
