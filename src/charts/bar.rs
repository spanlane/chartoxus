//! High-level [`BarChart`] composed from `<Chart>`, `<Svg>`, `<Grid>`,
//! `<Axis>`, `<Rule>`, `<Bars>`, `<Highlight>`, `<PointerOverlay>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{
    BarCornerMode, BarOrientation, ChartConfig, ChartDatum, LinearScale, Padding, StackMode,
};
use dioxus::prelude::*;

use crate::charts::{
    build_cartesian_interaction, chart_class, dataset_from_prop, grid_dasharray,
    resolve_stack_mode, series_override, with_default_slot,
};
use crate::context::{DEFAULT_INITIAL_DIMENSION, try_use_chart, use_chart};
use crate::primitives::{
    Axis, AxisCategoryFormat, AxisPlacement, AxisTickFormat, BarLabelSource, Bars, Chart, Grid,
    Highlight, KeyboardHitLayer, PointerOverlay, Rule, Svg, TooltipAnchor,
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
    /// Optional explicit per-side padding around the inner plot area.
    #[props(default)]
    pub padding: Option<Padding>,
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
    /// Strategy controlling which corners of each bar receive `bar_radius`.
    #[props(default)]
    pub corner_mode: BarCornerMode,
    /// Optional controlled active bar row index.
    #[props(default)]
    pub active_index: Option<usize>,
    /// Optional fill opacity applied to the active bar.
    #[props(default)]
    pub active_fill_opacity: Option<f64>,
    /// Optional stroke width applied to the active bar.
    #[props(default)]
    pub active_stroke_width: Option<f64>,
    /// Optional SVG `stroke-dasharray` applied to the active bar's stroke.
    #[props(default, into)]
    pub active_stroke_dasharray: Option<String>,
    /// Optional SVG `stroke-dashoffset` applied to the active bar's stroke.
    #[props(default)]
    pub active_stroke_dashoffset: Option<f64>,
    /// Category band inner padding ratio (default `0.20`).
    #[props(default = 0.20)]
    pub band_padding: f64,
    /// Sub-band inner padding ratio between grouped series bars (default `0.08`).
    #[props(default = 0.08)]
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
    /// Renders numeric or category labels next to each bar when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Source for outer bar labels when `show_labels == true`.
    #[props(default)]
    pub label_source: BarLabelSource,
    /// Optional pixel offset between a bar's outer edge and its label (defaults to `6.0`).
    #[props(default)]
    pub label_offset: Option<f64>,
    /// Optional CSS color for outer bar labels (defaults to `"var(--foreground, #111827)"`).
    #[props(default, into)]
    pub label_color: Option<String>,
    /// When `true` and `label_color` is `None`, outer bar labels inherit each
    /// bar's resolved fill color via `style="color: ...;"` + `fill="currentColor"`.
    #[props(default)]
    pub label_inherit_bar_color: bool,
    /// Optional source for an additional label rendered inside each bar.
    #[props(default)]
    pub inside_label_source: Option<BarLabelSource>,
    /// Optional CSS color for inside bar labels.
    #[props(default, into)]
    pub inside_label_color: Option<String>,
    /// Minimum pixel gap between visible horizontal axis ticks (default `5.0`).
    #[props(default = 5.0)]
    pub min_tick_gap: f64,
    /// When `true`, edge-clamps the first/last horizontal axis tick anchors
    /// (`text-anchor="start"` / `"end"`); defaults to `false` (centered ticks).
    #[props(default)]
    pub edge_clamp: bool,
    /// When `true`, selects visible horizontal ticks walking backward from the
    /// last tick (`Recharts` `preserveEnd`).
    #[props(default)]
    pub x_tick_preserve_end: bool,
    /// Tick label formatting for the numeric value axis.
    #[props(default)]
    pub y_tick_format: AxisTickFormat,
    /// Optional target number of ticks on the numeric value axis.
    #[props(default)]
    pub y_tick_count: Option<usize>,
    /// Optional tick margin in CSS pixels for the bottom X axis (defaults to `10.0`).
    #[props(default)]
    pub x_tick_margin: Option<f64>,
    /// Optional tick margin in CSS pixels for the left Y axis (defaults to `8.0`).
    #[props(default)]
    pub y_tick_margin: Option<f64>,
    /// Category label formatting for the bottom X axis.
    #[props(default)]
    pub x_category_format: AxisCategoryFormat,
    /// Category label formatting for the left Y axis.
    #[props(default)]
    pub y_category_format: AxisCategoryFormat,
    /// Custom SVG elements rendered inside `<Svg>` below `<Bars>`.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above `<Bars>`.
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Enables the dual-host CSS entry transition on the marks layer (default `true`).
    #[props(default = true)]
    pub animate: bool,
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
    corner_mode: BarCornerMode,
    active_index: Option<usize>,
    active_fill_opacity: Option<f64>,
    active_stroke_width: Option<f64>,
    active_stroke_dasharray: Option<String>,
    active_stroke_dashoffset: Option<f64>,
    band_padding: f64,
    group_padding: f64,
    show_grid: bool,
    grid_dashed: bool,
    show_x_axis: bool,
    show_y_axis: bool,
    show_zero_rule: bool,
    show_cursor: bool,
    show_labels: bool,
    label_source: BarLabelSource,
    label_offset: Option<f64>,
    label_color: Option<String>,
    label_inherit_bar_color: bool,
    inside_label_source: Option<BarLabelSource>,
    inside_label_color: Option<String>,
    min_tick_gap: f64,
    edge_clamp: bool,
    x_tick_preserve_end: bool,
    y_tick_format: AxisTickFormat,
    y_tick_count: Option<usize>,
    x_tick_margin: Option<f64>,
    y_tick_margin: Option<f64>,
    x_category_format: AxisCategoryFormat,
    y_category_format: AxisCategoryFormat,
    below_marks: Element,
    above_marks: Element,
    animate: bool,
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
    let effective_cursor = ctx.tooltip_cursor().unwrap_or(props.show_cursor);
    let dash = grid_dasharray(props.grid_dashed);
    let band_padding_outer = props.band_padding * 0.5;
    let (hit_spec, kb_targets) = build_cartesian_interaction(
        &ctx,
        &resolved_series,
        true,
        props.band_padding,
        band_padding_outer,
    );
    let default_anchors = hit_spec.datum_anchors(&ctx.layout.read());
    let has_above_marks = props.above_marks != VNode::empty();
    let has_labels = props.show_labels || props.inside_label_source.is_some();
    let series_opt_labels = series_opt.clone();

    let (entry_anim, marks_extra_style) = if crosses_zero {
        let layout = *ctx.layout.read();
        let zero_scale = LinearScale::new(
            domain,
            if is_horizontal {
                (layout.plot_x, layout.plot_x + layout.plot_width)
            } else {
                (layout.plot_y + layout.plot_height, layout.plot_y)
            },
        );
        let zero_pos = zero_scale.map(0.0);
        if is_horizontal {
            (
                "reveal-bar-x-zero",
                Some(format!("transform-origin: {zero_pos:.2}px 50%;")),
            )
        } else {
            (
                "reveal-bar-y-zero",
                Some(format!("transform-origin: 50% {zero_pos:.2}px;")),
            )
        }
    } else if is_horizontal {
        ("reveal-bar-x", None)
    } else {
        ("reveal-bar-y", None)
    };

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
                    category_format: props.x_category_format,
                    tick_margin: props.x_tick_margin.unwrap_or(10.0),
                    tick_count: if is_horizontal { props.y_tick_count } else { None },
                    min_tick_gap: Some(props.min_tick_gap),
                    edge_clamp: props.edge_clamp,
                    preserve_end: props.x_tick_preserve_end,
                }
            }
            if props.show_y_axis {
                Axis {
                    placement: AxisPlacement::Left,
                    format: if !is_horizontal { props.y_tick_format.clone() } else { AxisTickFormat::Number },
                    category_format: props.y_category_format,
                    tick_margin: props.y_tick_margin.unwrap_or(8.0),
                    tick_count: if !is_horizontal { props.y_tick_count } else { None },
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
        }
        Svg {
            marks_overlay: true,
            entry_animation: Some(entry_anim),
            animate: props.animate,
            extra_style: marks_extra_style,
            Bars {
                series_keys: series_opt,
                orientation: Some(props.orientation),
                stack_mode: Some(props.stack_mode),
                corner_radius: props.bar_radius,
                corner_mode: props.corner_mode,
                active_index: props.active_index,
                active_fill_opacity: props.active_fill_opacity,
                active_stroke_width: props.active_stroke_width,
                active_stroke_dasharray: props.active_stroke_dasharray,
                active_stroke_dashoffset: props.active_stroke_dashoffset,
                padding_inner: props.band_padding,
                padding_outer: band_padding_outer,
                group_padding: props.group_padding,
                show_labels: false,
                inside_label_source: None,
            }
        }
        if has_above_marks {
            Svg {
                static_overlay: true,
                {props.above_marks}
            }
        }
        if has_labels {
            Svg {
                marks_overlay: true,
                entry_animation: Some("reveal-labels-400"),
                animate: props.animate,
                Bars {
                    series_keys: series_opt_labels,
                    orientation: Some(props.orientation),
                    stack_mode: Some(props.stack_mode),
                    corner_radius: props.bar_radius,
                    corner_mode: props.corner_mode,
                    padding_inner: props.band_padding,
                    padding_outer: band_padding_outer,
                    group_padding: props.group_padding,
                    show_labels: props.show_labels,
                    label_source: props.label_source,
                    label_format: props.y_tick_format,
                    label_offset: props.label_offset.unwrap_or(6.0),
                    label_color: props.label_color,
                    label_inherit_bar_color: props.label_inherit_bar_color,
                    inside_label_source: props.inside_label_source,
                    inside_label_color: props.inside_label_color,
                    labels_only: true,
                }
            }
        }
        PointerOverlay { spec: hit_spec }
        KeyboardHitLayer { targets: kb_targets }
        if let Some(tooltip_el) = props.tooltip {
            TooltipAnchor {
                default_anchors: Some(default_anchors),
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

    let min_padding = if props.padding.is_none()
        && props.show_labels
        && props.orientation == BarOrientation::Vertical
    {
        let label_offset = props
            .label_offset
            .filter(|v| v.is_finite())
            .unwrap_or(6.0);
        let outer_ds = if props.data.is_empty() && !props.standalone {
            try_use_chart().map(|c| c.dataset.read().clone())
        } else {
            None
        };
        let rows: &[ChartDatum] = if !props.data.is_empty() {
            &props.data
        } else if let Some(ref ds) = outer_ds {
            &ds.rows
        } else {
            &[]
        };
        let mut has_positive = false;
        let mut has_negative = false;
        for row in rows {
            for (k, val) in &row.values {
                if !props.series.is_empty() && !props.series.iter().any(|s| s == k) {
                    continue;
                }
                if val.is_finite() {
                    if *val > 0.0 {
                        has_positive = true;
                    } else if *val < 0.0 {
                        has_negative = true;
                    }
                }
            }
        }
        let top = if has_positive || rows.is_empty() {
            (label_offset + 14.0).max(0.0)
        } else {
            0.0
        };
        let bottom = if !props.show_x_axis && has_negative {
            (label_offset + 16.0).max(0.0)
        } else {
            0.0
        };
        if top > 0.0 || bottom > 0.0 {
            Some(Padding::new(top, 0.0, bottom, 0.0))
        } else {
            None
        }
    } else {
        None
    };

    rsx! {
        Chart {
            dataset,
            config: props.config,
            id: props.id,
            standalone: props.standalone,
            initial_dimension,
            padding: props.padding,
            min_padding,
            orientation: props.orientation,
            reversed: props.reversed,
            stack_mode,
            band_padding: (props.band_padding, props.band_padding * 0.5),
            show_x_axis: props.show_x_axis,
            show_y_axis: props.show_y_axis,
            y_tick_count: props.y_tick_count.unwrap_or(5),
            exact_y_ticks: true,
            class,
            attributes: with_default_slot(props.attributes, "chart-bar"),
            BarChartBody {
                series: props.series,
                orientation: props.orientation,
                stack_mode,
                bar_radius: props.bar_radius,
                corner_mode: props.corner_mode,
                active_index: props.active_index,
                active_fill_opacity: props.active_fill_opacity,
                active_stroke_width: props.active_stroke_width,
                active_stroke_dasharray: props.active_stroke_dasharray,
                active_stroke_dashoffset: props.active_stroke_dashoffset,
                band_padding: props.band_padding,
                group_padding: props.group_padding,
                show_grid: props.show_grid,
                grid_dashed: props.grid_dashed,
                show_x_axis: props.show_x_axis,
                show_y_axis: props.show_y_axis,
                show_zero_rule: props.show_zero_rule,
                show_cursor: props.show_cursor,
                show_labels: props.show_labels,
                label_source: props.label_source,
                label_offset: props.label_offset,
                label_color: props.label_color,
                label_inherit_bar_color: props.label_inherit_bar_color,
                inside_label_source: props.inside_label_source,
                inside_label_color: props.inside_label_color,
                min_tick_gap: props.min_tick_gap,
                edge_clamp: props.edge_clamp,
                x_tick_preserve_end: props.x_tick_preserve_end,
                y_tick_format: props.y_tick_format,
                y_tick_count: props.y_tick_count,
                x_tick_margin: props.x_tick_margin,
                y_tick_margin: props.y_tick_margin,
                x_category_format: props.x_category_format,
                y_category_format: props.y_category_format,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                animate: props.animate,
                tooltip: props.tooltip,
            }
        }
    }
}
