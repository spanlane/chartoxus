//! High-level [`PieChart`] composed from `<Chart>`, `<Svg>`, `<Pie>`,
//! `<PointerOverlay spec: PointerHitSpec::PolarPie { ... }>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{
    ChartConfig, ChartDatum, Padding, PieLayoutParams, PieSort, compute_pie_slices,
    format_chart_number,
};
use dioxus::prelude::*;

use crate::charts::{chart_class, dataset_from_prop, with_default_slot};
use crate::context::{DEFAULT_INITIAL_DIMENSION, resolve_polar_dataset, use_chart};
use crate::primitives::{
    Chart, KeyboardHitLayer, KeyboardHitTarget, Pie, PointerHitSpec, PointerOverlay, Svg,
    TooltipAnchor,
};

/// Properties for the high-level [`PieChart`] component.
#[derive(Props, Clone, PartialEq)]
pub struct PieChartProps {
    /// Optional dataset rows; when empty, adopts the outer [`crate::ChartContext`] dataset.
    #[props(default)]
    pub data: Vec<ChartDatum>,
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
    /// Value key extracted from each datum; defaults to first series key or `"value"`.
    #[props(default, into)]
    pub value_key: Option<String>,
    /// Inner radius in CSS pixels (`0.0` for solid pie, `> 0.0` for donut).
    #[props(default = 0.0)]
    pub inner_radius: f64,
    /// Outer radius in CSS pixels (default `100.0`).
    #[props(default = 100.0)]
    pub outer_radius: f64,
    /// Angular padding between adjacent slices in degrees (default `0.0`).
    #[props(default = 0.0)]
    pub pad_angle: f64,
    /// Corner radius applied to each slice in CSS pixels (default `0.0`).
    #[props(default = 0.0)]
    pub corner_radius: f64,
    /// Start angle in degrees (`0.0` = 12 o'clock, clockwise; default `0.0`).
    #[props(default = 0.0)]
    pub start_angle: f64,
    /// End angle in degrees (`360.0` = full circle; default `360.0`).
    #[props(default = 360.0)]
    pub end_angle: f64,
    /// Slice sorting strategy (default [`PieSort::None`]).
    #[props(default)]
    pub sort: PieSort,
    /// Extra outer radius added to the active slice (default `0.0`).
    #[props(default = 0.0)]
    pub active_outer_radius_offset: f64,
    /// Renders slice value labels at slice centroids when `true` (default `true`).
    #[props(default = true)]
    pub show_labels: bool,
    /// Custom SVG elements rendered inside `<Svg>` below `<Pie>`.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above `<Pie>` (for example, `<CenterLabel>`).
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Optional tooltip content rendered inside `<TooltipAnchor>`.
    #[props(default, into)]
    pub tooltip: Option<Element>,
    /// Additional CSS classes appended to `"cx-pie-chart"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML global attributes forwarded to `<Chart>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct PieChartBodyProps {
    value_key: Option<String>,
    inner_radius: f64,
    outer_radius: f64,
    pad_angle: f64,
    corner_radius: f64,
    start_angle: f64,
    end_angle: f64,
    sort: PieSort,
    active_outer_radius_offset: f64,
    show_labels: bool,
    below_marks: Element,
    above_marks: Element,
    tooltip: Option<Element>,
}

#[component]
fn PieChartBody(props: PieChartBodyProps) -> Element {
    let ctx = use_chart();
    let (w, h) = *ctx.canvas_size.read();
    let cx = w * 0.5;
    let cy = h * 0.5;
    let outer_radius = if props.outer_radius.is_finite() && props.outer_radius > 0.0 {
        props.outer_radius
    } else {
        (w.min(h) * 0.5 - 16.0).max(16.0)
    };
    let fallback_keys = ctx.series_keys();
    let active_index = ctx.active_index();

    let slices = {
        let dataset = ctx.dataset.read();
        let (polar_dataset, value_key) =
            resolve_polar_dataset(&dataset, props.value_key.as_deref(), &fallback_keys);
        compute_pie_slices(
            &polar_dataset,
            &value_key,
            &PieLayoutParams {
                cx,
                cy,
                inner_radius: props.inner_radius.max(0.0),
                outer_radius,
                start_angle_deg: props.start_angle,
                end_angle_deg: props.end_angle,
                pad_angle_deg: props.pad_angle,
                corner_radius: props.corner_radius,
                sort: props.sort,
                active_index,
                active_outer_radius_offset: props.active_outer_radius_offset,
            },
        )
    };

    let kb_targets: Vec<KeyboardHitTarget> = slices
        .iter()
        .map(|s| {
            let (ax, ay) = s.centroid;
            KeyboardHitTarget {
                datum_index: s.index,
                series_key: None,
                label: format!("{}: {}", s.label, format_chart_number(s.value)),
                x: (ax - 12.0).max(0.0),
                y: (ay - 12.0).max(0.0),
                width: 24.0,
                height: 24.0,
                anchor_x: ax,
                anchor_y: ay,
            }
        })
        .collect();

    let hit_spec = PointerHitSpec::PolarPie { cx, cy, slices };

    rsx! {
        Svg {
            {props.below_marks}
            Pie {
                value_key: props.value_key,
                cx: Some(cx),
                cy: Some(cy),
                inner_radius: props.inner_radius,
                outer_radius: Some(outer_radius),
                active_outer_radius_offset: props.active_outer_radius_offset,
                pad_angle_deg: props.pad_angle,
                corner_radius: props.corner_radius,
                start_angle_deg: props.start_angle,
                end_angle_deg: props.end_angle,
                sort: props.sort,
                show_labels: props.show_labels,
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

/// High-level pie and donut chart supporting active slice expansion, slice
/// labels, `above_marks` center labels, and polar pointer/keyboard hit-testing.
#[component]
pub fn PieChart(props: PieChartProps) -> Element {
    let dataset = dataset_from_prop(&props.data);
    let initial_dimension = props.initial_dimension.unwrap_or(DEFAULT_INITIAL_DIMENSION);
    let class = chart_class("cx-pie-chart", props.class.as_deref());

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
            attributes: with_default_slot(props.attributes, "chart-pie"),
            PieChartBody {
                value_key: props.value_key,
                inner_radius: props.inner_radius,
                outer_radius: props.outer_radius,
                pad_angle: props.pad_angle,
                corner_radius: props.corner_radius,
                start_angle: props.start_angle,
                end_angle: props.end_angle,
                sort: props.sort,
                active_outer_radius_offset: props.active_outer_radius_offset,
                show_labels: props.show_labels,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                tooltip: props.tooltip,
            }
        }
    }
}
