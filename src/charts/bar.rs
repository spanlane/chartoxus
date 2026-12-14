//! High-level [`BarChart`] composed from `<Chart>`, `<Svg>`, `<Grid>`,
//! `<Axis>`, `<Rule>`, `<Bars>`, `<Highlight>`, `<PointerOverlay>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{BarOrientation, ChartConfig, ChartDatum, StackMode};
use dioxus::prelude::*;

use crate::charts::{
    build_cartesian_interaction, chart_class, dataset_from_prop, grid_dasharray,
    resolve_stack_mode, series_override, with_default_slot,
};
use crate::context::{DEFAULT_INITIAL_DIMENSION, use_chart};
use crate::primitives::{
    Axis, AxisPlacement, AxisTickFormat, Bars, Chart, Grid, Highlight, KeyboardHitLayer,
    PointerOverlay, Rule, Svg, TooltipAnchor,
};

/// Properties for the high-level [`BarChart`] component.
#[derive(Props, Clone, PartialEq)]
pub struct BarChartProps {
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
    /// Stacks series when `true` (ignored if `stack_mode` is explicitly set).
    #[props(default)]
    pub stacked: bool,
    /// Explicit stacking mode override (`None`, `Stacked`, `Expand`, `Diverging`).
    #[props(default)]
    pub stack_mode: Option<StackMode>,
    /// Bar orientation (`Vertical` default, or `Horizontal`).
    #[props(default)]
    pub orientation: BarOrientation,
    /// Reverses the horizontal category axis (`right..left` instead of `left..right`)
    /// when `true` in vertical orientation.
    #[props(default)]
    pub reversed: bool,
    /// Outer-edge corner radius in CSS pixels (default `4.0`).
    #[props(default = 4.0)]
    pub bar_radius: f64,
    /// Category band inner padding ratio (default `0.25`).
    #[props(default = 0.25)]
    pub band_padding: f64,
    /// Sub-band inner padding ratio between grouped series bars (default `0.12`).
    #[props(default = 0.12)]
    pub group_padding: f64,
    /// Renders plot gridlines when `true` (default `true`).
    #[props(default = true)]
    pub show_grid: bool,
    /// Uses dashed gridlines (`"3 3"`) when `true` (default `false`).
    #[props(default)]
    pub grid_dashed: bool,
    /// Renders the bottom X axis when `true` (default `true`).
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Renders the left Y axis when `true` (default `true`).
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Renders a `<Rule>` at `0.0` whenever the value domain crosses zero (default `true`).
    #[props(default = true)]
    pub show_zero_rule: bool,
    /// Renders an SVG hover/pin `<Highlight>` band when `true` (default `false`).
    #[props(default)]
    pub show_cursor: bool,
    /// Renders numeric value labels next to each bar when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Minimum pixel gap between visible horizontal axis ticks (default `32.0`).
    #[props(default = 32.0)]
    pub min_tick_gap: f64,
    /// Tick label formatting for the numeric value axis.
    #[props(default)]
    pub y_tick_format: AxisTickFormat,
    /// Custom SVG elements rendered inside `<Svg>` below `<Bars>`.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above `<Bars>`.
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Optional tooltip content rendered inside `<TooltipAnchor>`.
    #[props(default, into)]
    pub tooltip: Option<Element>,
    /// Additional CSS classes appended to `"cx-bar-chart"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML global attributes forwarded to `<Chart>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct BarChartBodyProps {
    series: Vec<String>,
    orientation: BarOrientation,
    stack_mode: StackMode,
    bar_radius: f64,
    band_padding: f64,
    group_padding: f64,
    show_grid: bool,
    grid_dashed: bool,
    show_x_axis: bool,
    show_y_axis: bool,
    show_zero_rule: bool,
    show_cursor: bool,
    show_labels: bool,
    min_tick_gap: f64,
    y_tick_format: AxisTickFormat,
    below_marks: Element,
    above_marks: Element,
    tooltip: Option<Element>,
}

#[component]
fn BarChartBody(props: BarChartBodyProps) -> Element {
    let ctx = use_chart();
    let series_opt = series_override(&props.series);
    let resolved_series = match series_opt {
        Some(ref keys) => keys.clone(),
        None => ctx.series_keys(),
    };
    let domain = *ctx.value_domain.read();
    let crosses_zero = domain.0 < 0.0 && domain.1 > 0.0;
    let is_horizontal = props.orientation == BarOrientation::Horizontal;
    let effective_cursor = match ctx.tooltip_cursor() {
        Some(c) => props.show_cursor || c,
        None => props.show_cursor,
    };
    let dash = grid_dasharray(props.grid_dashed);
    let (hit_spec, kb_targets) = build_cartesian_interaction(
        &ctx,
        &resolved_series,
        true,
        props.band_padding,
        0.1,
    );

    rsx! {
        Svg {
            if props.show_grid {
                Grid {
                    horizontal: !is_horizontal,
                    vertical: is_horizontal,
                    stroke_dasharray: dash,
                }
            }
            if props.show_x_axis {
                Axis {
                    placement: AxisPlacement::Bottom,
                    format: if is_horizontal { props.y_tick_format.clone() } else { AxisTickFormat::Number },
                    min_tick_spacing: props.min_tick_gap,
                }
            }
            if props.show_y_axis {
                Axis {
                    placement: AxisPlacement::Left,
                    format: if !is_horizontal { props.y_tick_format.clone() } else { AxisTickFormat::Number },
                }
            }
            if props.show_zero_rule && crosses_zero {
                if is_horizontal {
                    Rule { x: Some(0.0) }
                } else {
                    Rule { y: Some(0.0) }
                }
            }
            {props.below_marks}
            if effective_cursor {
                Highlight { show_line: false, show_band: true }
            }
            Bars {
                series_keys: series_opt,
                orientation: Some(props.orientation),
                stack_mode: Some(props.stack_mode),
                corner_radius: props.bar_radius,
                padding_inner: props.band_padding,
                padding_outer: 0.1,
                group_padding: props.group_padding,
                show_labels: props.show_labels,
                label_format: props.y_tick_format,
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

/// High-level vertical or horizontal bar chart (grouped, stacked, 100% expand,
/// or diverging with negative zero-rule baseline).
#[component]
pub fn BarChart(props: BarChartProps) -> Element {
    let stack_mode = resolve_stack_mode(props.stacked, props.stack_mode);
    let dataset = dataset_from_prop(&props.data);
    let initial_dimension = props.initial_dimension.unwrap_or(DEFAULT_INITIAL_DIMENSION);
    let class = chart_class("cx-bar-chart", props.class.as_deref());

    rsx! {
        Chart {
            dataset,
            config: props.config,
            id: props.id,
            standalone: props.standalone,
            initial_dimension,
            orientation: props.orientation,
            reversed: props.reversed,
            stack_mode,
            show_x_axis: props.show_x_axis,
            show_y_axis: props.show_y_axis,
            class,
            attributes: with_default_slot(props.attributes, "chart-bar"),
            BarChartBody {
                series: props.series,
                orientation: props.orientation,
                stack_mode,
                bar_radius: props.bar_radius,
                band_padding: props.band_padding,
                group_padding: props.group_padding,
                show_grid: props.show_grid,
                grid_dashed: props.grid_dashed,
                show_x_axis: props.show_x_axis,
                show_y_axis: props.show_y_axis,
                show_zero_rule: props.show_zero_rule,
                show_cursor: props.show_cursor,
                show_labels: props.show_labels,
                min_tick_gap: props.min_tick_gap,
                y_tick_format: props.y_tick_format,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                tooltip: props.tooltip,
            }
        }
    }
}
