//! High-level [`AreaChart`] composed from `<Chart>`, `<Svg>`, `<Grid>`,
//! `<Axis>`, `<Rule>`, `<Area>`, `<Highlight>`, `<PointerOverlay>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{ChartConfig, ChartDatum, CurveKind, StackMode};
use dioxus::prelude::*;

use crate::charts::{
    build_cartesian_interaction, chart_class, dataset_from_prop, grid_dasharray, resolve_curve,
    resolve_stack_mode, series_override, with_default_slot,
};
use crate::context::{DEFAULT_INITIAL_DIMENSION, use_chart};
use crate::primitives::{
    Area, Axis, AxisPlacement, AxisTickFormat, Chart, Grid, Highlight, KeyboardHitLayer,
    PointerOverlay, Rule, Svg, TooltipAnchor,
};

/// Properties for the high-level [`AreaChart`] component.
#[derive(Props, Clone, PartialEq)]
pub struct AreaChartProps {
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
    /// Reverses the horizontal category axis (`right..left` instead of `left..right`)
    /// when `true`.
    #[props(default)]
    pub reversed: bool,
    /// Stacks series when `true` (ignored if `stack_mode` is explicitly set; default `false`).
    #[props(default)]
    pub stacked: bool,
    /// Explicit stacking mode override (`None`, `Stacked`, `Expand`, `Diverging`).
    #[props(default)]
    pub stack_mode: Option<StackMode>,
    /// Uses [`CurveKind::MonotoneX`] when `true` and [`CurveKind::Linear`] when `false`
    /// (ignored if `curve` is explicitly set; default `true`).
    #[props(default = true)]
    pub smooth: bool,
    /// Explicit curve interpolation algorithm overriding `smooth`.
    #[props(default)]
    pub curve: Option<CurveKind>,
    /// Fills each area with a Blitz-compatible `<SeriesLinearGradient>` when `true` (default `true`).
    #[props(default = true)]
    pub gradient: bool,
    /// Solid fill opacity when `gradient == false` (default `0.25`).
    #[props(default = 0.25)]
    pub fill_opacity: f64,
    /// Top-edge stroke width in CSS pixels (default `2.0`).
    #[props(default = 2.0)]
    pub stroke_width: f64,
    /// Renders dot markers at every defined top-edge vertex when `true` (default `false`).
    #[props(default)]
    pub show_dots: bool,
    /// Radius of vertex dots in CSS pixels (default `3.5`).
    #[props(default = 3.5)]
    pub dot_radius: f64,
    /// Renders horizontal plot gridlines when `true` (default `true`).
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
    /// Minimum pixel gap between visible X-axis ticks (default `32.0`).
    #[props(default = 32.0)]
    pub min_tick_gap: f64,
    /// Renders an SVG hover/pin `<Highlight>` cursor line when `true` (default `true`).
    #[props(default = true)]
    pub show_cursor: bool,
    /// Tick label formatting for the Y value axis.
    #[props(default)]
    pub y_tick_format: AxisTickFormat,
    /// Custom SVG elements rendered inside `<Svg>` below `<Area>`.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above `<Area>`.
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Optional tooltip content rendered inside `<TooltipAnchor>`.
    #[props(default, into)]
    pub tooltip: Option<Element>,
    /// Additional CSS classes appended to `"cx-area-chart"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML global attributes forwarded to `<Chart>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct AreaChartBodyProps {
    series: Vec<String>,
    stack_mode: StackMode,
    curve: CurveKind,
    gradient: bool,
    fill_opacity: f64,
    stroke_width: f64,
    show_dots: bool,
    dot_radius: f64,
    show_grid: bool,
    grid_dashed: bool,
    show_x_axis: bool,
    show_y_axis: bool,
    min_tick_gap: f64,
    show_cursor: bool,
    y_tick_format: AxisTickFormat,
    below_marks: Element,
    above_marks: Element,
    tooltip: Option<Element>,
}

#[component]
fn AreaChartBody(props: AreaChartBodyProps) -> Element {
    let ctx = use_chart();
    let series_opt = series_override(&props.series);
    let resolved_series = match series_opt {
        Some(ref keys) => keys.clone(),
        None => ctx.series_keys(),
    };
    let domain = *ctx.value_domain.read();
    let crosses_zero = domain.0 < 0.0 && domain.1 > 0.0;
    let effective_cursor = props.show_cursor && ctx.tooltip_cursor() != Some(false);
    let dash = grid_dasharray(props.grid_dashed);
    let (hit_spec, kb_targets) =
        build_cartesian_interaction(&ctx, &resolved_series, false, 0.2, 0.1);

    rsx! {
        Svg {
            if props.show_grid {
                Grid {
                    horizontal: true,
                    vertical: false,
                    stroke_dasharray: dash,
                }
            }
            if props.show_x_axis {
                Axis {
                    placement: AxisPlacement::Bottom,
                    min_tick_spacing: props.min_tick_gap,
                }
            }
            if props.show_y_axis {
                Axis {
                    placement: AxisPlacement::Left,
                    format: props.y_tick_format,
                }
            }
            if crosses_zero {
                Rule { y: Some(0.0) }
            }
            {props.below_marks}
            if effective_cursor {
                Highlight { show_line: true, show_band: false }
            }
            Area {
                series_keys: series_opt,
                stack_mode: Some(props.stack_mode),
                curve: props.curve,
                gradient: props.gradient,
                fill_opacity: props.fill_opacity,
                stroke_width: props.stroke_width,
                show_dots: props.show_dots,
                dot_radius: props.dot_radius,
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

/// High-level area chart supporting stacked, 100% expand, diverging,
/// gradient (`stop-color="currentColor"`), and solid fills.
#[component]
pub fn AreaChart(props: AreaChartProps) -> Element {
    let stack_mode = resolve_stack_mode(props.stacked, props.stack_mode);
    let curve = resolve_curve(props.smooth, props.curve);
    let dataset = dataset_from_prop(&props.data);
    let initial_dimension = props.initial_dimension.unwrap_or(DEFAULT_INITIAL_DIMENSION);
    let class = chart_class("cx-area-chart", props.class.as_deref());

    rsx! {
        Chart {
            dataset,
            config: props.config,
            id: props.id,
            standalone: props.standalone,
            initial_dimension,
            reversed: props.reversed,
            stack_mode,
            show_x_axis: props.show_x_axis,
            show_y_axis: props.show_y_axis,
            class,
            attributes: with_default_slot(props.attributes, "chart-area"),
            AreaChartBody {
                series: props.series,
                stack_mode,
                curve,
                gradient: props.gradient,
                fill_opacity: props.fill_opacity,
                stroke_width: props.stroke_width,
                show_dots: props.show_dots,
                dot_radius: props.dot_radius,
                show_grid: props.show_grid,
                grid_dashed: props.grid_dashed,
                show_x_axis: props.show_x_axis,
                show_y_axis: props.show_y_axis,
                min_tick_gap: props.min_tick_gap,
                show_cursor: props.show_cursor,
                y_tick_format: props.y_tick_format,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                tooltip: props.tooltip,
            }
        }
    }
}
