//! High-level [`RadarChart`] composed from `<Chart>`, `<Svg>`, `<RadarGrid>`,
//! `<RadarSeries>`, `<PointerOverlay spec: PointerHitSpec::PolarRadar { ... }>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{
    ChartConfig, ChartDatum, Padding, RadarGridShape, RadarLayoutParams, compute_radar_layout,
    format_chart_number,
};
use dioxus::prelude::*;

use crate::charts::{chart_class, dataset_from_prop, series_override, with_default_slot};
use crate::context::{DEFAULT_INITIAL_DIMENSION, use_chart};
use crate::primitives::{
    Chart, KeyboardHitLayer, KeyboardHitTarget, PointerHitSpec, PointerOverlay, RadarGrid,
    RadarSeries, Svg, TooltipAnchor,
};

/// Properties for the high-level [`RadarChart`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RadarChartProps {
    /// Optional dataset rows; when empty, adopts the outer [`crate::ChartContext`] dataset.
    #[props(default)]
    pub data: Vec<ChartDatum>,
    /// Optional ordered subset of series keys; defaults to `ctx.series_keys()`.
    #[props(default)]
    pub series: Vec<String>,
    /// Optional series configuration synchronized into [`crate::ChartContext`].
    #[props(default)]
    pub config: Option<ChartConfig>,
    /// Optional deterministic chart identifier (`data-chart`).
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional fallback `(width, height)` prior to first host measurement.
    #[props(default)]
    pub initial_dimension: Option<(f64, f64)>,
    /// When `true`, forces an isolated [`crate::ChartContext`] instead of adopting an ancestor.
    #[props(default)]
    pub standalone: bool,
    /// Number of concentric radar grid rings (default `4`).
    #[props(default = 4)]
    pub grid_levels: usize,
    /// Grid ring geometry (`Polygon` default, or `Circle`).
    #[props(default)]
    pub grid_shape: RadarGridShape,
    /// Renders concentric grid rings and radial spokes when `true` (default `true`).
    #[props(default = true)]
    pub show_grid: bool,
    /// Renders axis category labels around the perimeter when `true` (default `true`).
    #[props(default = true)]
    pub show_labels: bool,
    /// Renders dots at every series vertex when `true` (default `false`).
    #[props(default)]
    pub show_dots: bool,
    /// Polygon fill opacity (default `0.25`).
    #[props(default = 0.25)]
    pub fill_opacity: f64,
    /// Polygon stroke width in CSS pixels (default `2.0`).
    #[props(default = 2.0)]
    pub stroke_width: f64,
    /// Custom SVG elements rendered inside `<Svg>` below `<RadarSeries>`.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above `<RadarSeries>`.
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Optional tooltip content rendered inside `<TooltipAnchor>`.
    #[props(default, into)]
    pub tooltip: Option<Element>,
    /// Additional CSS classes appended to `"cx-radar-chart"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML global attributes forwarded to `<Chart>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct RadarChartBodyProps {
    series: Vec<String>,
    grid_levels: usize,
    grid_shape: RadarGridShape,
    show_grid: bool,
    show_labels: bool,
    show_dots: bool,
    fill_opacity: f64,
    stroke_width: f64,
    below_marks: Element,
    above_marks: Element,
    tooltip: Option<Element>,
}

#[component]
fn RadarChartBody(props: RadarChartBodyProps) -> Element {
    let ctx = use_chart();
    let series_opt = series_override(&props.series);
    let resolved_series = match series_opt {
        Some(ref keys) => keys.clone(),
        None => ctx.series_keys(),
    };

    let (w, h) = *ctx.canvas_size.read();
    let cx = w * 0.5;
    let cy = h * 0.5;
    let max_radius = (w.min(h) * 0.5 - 32.0).max(20.0);

    let (anchors, kb_targets) = {
        let dataset = ctx.dataset.read();
        let config = ctx.config.read();
        let layout = compute_radar_layout(
            &dataset,
            &resolved_series,
            &RadarLayoutParams {
                cx,
                cy,
                radius: max_radius,
                levels: props.grid_levels.max(1),
                grid_shape: props.grid_shape,
                max_value: None,
                label_offset: 14.0,
                start_angle_deg: 0.0,
            },
        );

        let mut anchors = Vec::with_capacity(layout.spokes.len());
        let mut targets = Vec::with_capacity(layout.spokes.len());

        for spoke in &layout.spokes {
            let anchor = layout
                .series
                .first()
                .and_then(|s| s.points.get(spoke.index).copied())
                .unwrap_or(spoke.end);
            anchors.push(anchor);

            let label = if let Some(row) = dataset.rows.get(spoke.index) {
                let mut parts = Vec::new();
                for key in &resolved_series {
                    if let Some(val) = row.try_value_for(key) {
                        let name = config.get(key).map(|c| c.label.as_str()).unwrap_or(key);
                        parts.push(format!("{name}: {}", format_chart_number(val)));
                    }
                }
                if parts.is_empty() {
                    spoke.label.clone()
                } else {
                    format!("{}: {}", spoke.label, parts.join(", "))
                }
            } else {
                spoke.label.clone()
            };

            targets.push(KeyboardHitTarget {
                datum_index: spoke.index,
                series_key: None,
                label,
                x: (spoke.end.0 - 12.0).max(0.0),
                y: (spoke.end.1 - 12.0).max(0.0),
                width: 24.0,
                height: 24.0,
                anchor_x: anchor.0,
                anchor_y: anchor.1,
            });
        }

        (anchors, targets)
    };

    let hit_spec = PointerHitSpec::PolarRadar {
        cx,
        cy,
        max_radius,
        anchors,
    };

    rsx! {
        Svg {
            if props.show_grid {
                RadarGrid {
                    levels: props.grid_levels,
                    shape: props.grid_shape,
                    cx: Some(cx),
                    cy: Some(cy),
                    max_radius: Some(max_radius),
                    show_labels: props.show_labels,
                }
            }
            {props.below_marks}
            RadarSeries {
                series_keys: series_opt,
                cx: Some(cx),
                cy: Some(cy),
                max_radius: Some(max_radius),
                fill_opacity: props.fill_opacity,
                stroke_width: props.stroke_width,
                show_dots: props.show_dots,
            }
            {props.above_marks}
        }
        PointerOverlay { spec: hit_spec }
        KeyboardHitLayer { targets: kb_targets }
        if let Some(tooltip_el) = props.tooltip {
            TooltipAnchor {
                {tooltip_el}
            }
        }
    }
}

/// High-level radar/spider chart supporting polygon or circular grids,
/// filled/stroked series polygons, vertex dots, and spoke hit-testing.
#[component]
pub fn RadarChart(props: RadarChartProps) -> Element {
    let dataset = dataset_from_prop(&props.data);
    let initial_dimension = props.initial_dimension.unwrap_or(DEFAULT_INITIAL_DIMENSION);
    let class = chart_class("cx-radar-chart", props.class.as_deref());

    rsx! {
        Chart {
            dataset,
            config: props.config,
            id: props.id,
            standalone: props.standalone,
            initial_dimension,
            padding: Some(Padding::new(0.0, 0.0, 0.0, 0.0)),
            show_x_axis: false,
            show_y_axis: false,
            class,
            attributes: with_default_slot(props.attributes, "chart-radar"),
            RadarChartBody {
                series: props.series,
                grid_levels: props.grid_levels,
                grid_shape: props.grid_shape,
                show_grid: props.show_grid,
                show_labels: props.show_labels,
                show_dots: props.show_dots,
                fill_opacity: props.fill_opacity,
                stroke_width: props.stroke_width,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                tooltip: props.tooltip,
            }
        }
    }
}
