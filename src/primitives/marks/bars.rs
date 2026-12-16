//! `<Bars>` SVG mark primitive supporting vertical & horizontal layouts,
//! grouped/stacked/expand/diverging bars, directional rounded corners,
//! per-datum color overrides, active-series opacity dimming, and value labels.

use chartcore::{
    BarCornerMode, BarLayoutParams, BarOrientation, StackMode, compute_bars_with_corner_mode,
    sanitize_css_value,
};
use dioxus::prelude::*;

use crate::context::use_chart;
use crate::primitives::axis::{AxisTickFormat, format_axis_tick};
use crate::primitives::marks::{
    DEFAULT_BAND_PADDING_INNER, DEFAULT_BAND_PADDING_OUTER, DEFAULT_DIMMED_OPACITY, merge_class,
    resolve_mark_color, resolve_mark_series_keys, resolve_series_opacity,
};

/// Source text rendered for bar or point data labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarLabelSource {
    /// Render the formatted numeric value.
    #[default]
    Value,
    /// Render the datum's category label (`row.label`).
    Category,
}

/// Properties for the [`Bars`] SVG mark primitive.
#[derive(Props, Clone, PartialEq)]
pub struct BarsProps {
    /// Optional explicit subset/order of series keys; defaults to `ctx.series_keys()`.
    #[props(default)]
    pub series_keys: Option<Vec<String>>,
    /// Optional orientation override; defaults to `ctx.orientation`.
    #[props(default)]
    pub orientation: Option<BarOrientation>,
    /// Optional stacking mode override; defaults to `ctx.stack_mode`.
    #[props(default)]
    pub stack_mode: Option<StackMode>,
    /// Outer-edge corner radius in CSS pixels (default `4.0`).
    #[props(default = 4.0)]
    pub corner_radius: f64,
    /// Strategy controlling which corners of each bar receive `corner_radius`.
    #[props(default)]
    pub corner_mode: BarCornerMode,
    /// Optional controlled active bar row index (takes precedence over interaction state).
    #[props(default)]
    pub active_index: Option<usize>,
    /// Optional fill opacity applied to the active bar.
    #[props(default)]
    pub active_fill_opacity: Option<f64>,
    /// Optional stroke width applied to the active bar via a Blitz-safe sibling `<path>`.
    #[props(default)]
    pub active_stroke_width: Option<f64>,
    /// Optional SVG `stroke-dasharray` applied to the active bar's stroke `<path>`.
    #[props(default, into)]
    pub active_stroke_dasharray: Option<String>,
    /// Optional SVG `stroke-dashoffset` applied to the active bar's stroke `<path>`.
    #[props(default)]
    pub active_stroke_dashoffset: Option<f64>,
    /// Category band inner padding ratio (default `0.2`).
    #[props(default = DEFAULT_BAND_PADDING_INNER)]
    pub padding_inner: f64,
    /// Category band outer padding ratio (default `0.1`).
    #[props(default = DEFAULT_BAND_PADDING_OUTER)]
    pub padding_outer: f64,
    /// Sub-band inner padding ratio between grouped series bars (default `0.15`).
    #[props(default = 0.15)]
    pub group_padding: f64,
    /// Opacity applied to non-active series when another series is focused (default `0.25`).
    #[props(default = DEFAULT_DIMMED_OPACITY)]
    pub dimmed_opacity: f64,
    /// Renders value or category labels next to each bar when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Source for outer bar labels when `show_labels == true` (default `Value`).
    #[props(default)]
    pub label_source: BarLabelSource,
    /// Formatting applied to bar value labels when `show_labels == true`.
    #[props(default)]
    pub label_format: AxisTickFormat,
    /// Pixel offset between a bar's outer edge and its value label (default `6.0`).
    #[props(default = 6.0)]
    pub label_offset: f64,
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
    /// Optional CSS color for inside bar labels (defaults to `"var(--background, #ffffff)"`).
    #[props(default, into)]
    pub inside_label_color: Option<String>,
    /// When `true`, renders ONLY inside/outer bar labels inside
    /// `<g data-chart-bar-labels>` without bar paths, active strokes, or
    /// `data-chart-bars` wrapper.
    #[props(default)]
    pub labels_only: bool,
    /// Additional CSS classes appended to `"cx-bars"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// SVG bar mark primitive powered by [`chartcore::compute_bars`].
#[component]
pub fn Bars(props: BarsProps) -> Element {
    let ctx = use_chart();
    let dataset = ctx.dataset.read();
    let series_keys = resolve_mark_series_keys(&ctx, props.series_keys.as_deref());
    if dataset.is_empty() || series_keys.is_empty() {
        return rsx! {};
    }
    if props.labels_only && !props.show_labels && props.inside_label_source.is_none() {
        return rsx! {};
    }

    let orientation = props.orientation.unwrap_or_else(|| *ctx.orientation.read());
    let stack_mode = props.stack_mode.unwrap_or_else(|| *ctx.stack_mode.read());
    let active_series = ctx.active_series();
    let active_index = ctx.active_index();

    let band_scale = ctx.category_band_scale(props.padding_inner, props.padding_outer);
    let value_scale = ctx.linear_value_scale();

    let params = BarLayoutParams {
        orientation,
        stack_mode,
        corner_radius: props.corner_radius,
        group_padding: props.group_padding,
    };

    let bars = compute_bars_with_corner_mode(
        &dataset,
        &series_keys,
        &band_scale,
        &value_scale,
        &params,
        props.corner_mode,
    );
    let group_class = merge_class("cx-bars", props.class.as_deref());
    let label_offset = if props.label_offset.is_finite() {
        props.label_offset
    } else {
        6.0
    };
    let effective_active_index = props.active_index.or(active_index);
    let active_stroke_width = props
        .active_stroke_width
        .filter(|w| w.is_finite() && *w > 0.0);
    let explicit_label_color = props
        .label_color
        .as_deref()
        .and_then(sanitize_css_value);
    let inside_label_color = props
        .inside_label_color
        .as_deref()
        .unwrap_or("var(--background, #ffffff)");

    if props.labels_only {
        let label_group_class = merge_class("cx-bar-labels", props.class.as_deref());
        return rsx! {
            g {
                "data-chart-bar-labels": "",
                class: "{label_group_class}",
                for bar in bars.iter() {
                    if !bar.path.is_empty() {
                        {
                            let color = resolve_mark_color(
                                &bar.series_key,
                                bar.series_index,
                                bar.color.as_deref(),
                            );
                            let key = format!("bar-label-{}-{}", bar.series_index, bar.row_index);
                            let is_negative = bar.value < 0.0
                                || (bar.interval.0 < 0.0 && bar.interval.1 <= 0.0)
                                || bar.interval.1 < bar.interval.0;

                            let format_label = |src: BarLabelSource| -> String {
                                match src {
                                    BarLabelSource::Value => {
                                        format_axis_tick(bar.value, &props.label_format)
                                    }
                                    BarLabelSource::Category => dataset
                                        .rows
                                        .get(bar.row_index)
                                        .map(|r| r.label.clone())
                                        .unwrap_or_default(),
                                }
                            };

                            let label_el = if props.show_labels {
                                let label_text = format_label(props.label_source);
                                let (lx, ly, anchor, baseline) = match (orientation, is_negative) {
                                    (BarOrientation::Vertical, false) => (
                                        bar.x + bar.width * 0.5,
                                        bar.y - label_offset,
                                        "middle",
                                        "auto",
                                    ),
                                    (BarOrientation::Vertical, true) => (
                                        bar.x + bar.width * 0.5,
                                        bar.y + bar.height + label_offset + 10.0,
                                        "middle",
                                        "auto",
                                    ),
                                    (BarOrientation::Horizontal, false) => (
                                        bar.x + bar.width + label_offset,
                                        bar.y + bar.height * 0.5,
                                        "start",
                                        "central",
                                    ),
                                    (BarOrientation::Horizontal, true) => (
                                        bar.x - label_offset,
                                        bar.y + bar.height * 0.5,
                                        "end",
                                        "central",
                                    ),
                                };
                                let effective_label_color =
                                    if let Some(ref explicit) = explicit_label_color {
                                        explicit.as_str()
                                    } else if props.label_inherit_bar_color {
                                        color.as_str()
                                    } else {
                                        "var(--foreground, #111827)"
                                    };
                                let label_style = format!("color: {effective_label_color};");
                                Some(rsx! {
                                    text {
                                        "data-chart-bar-label": "",
                                        "data-series": "{bar.series_key}",
                                        "data-index": "{bar.row_index}",
                                        class: "cx-bar-label",
                                        x: "{lx:.2}",
                                        y: "{ly:.2}",
                                        text_anchor: "{anchor}",
                                        dominant_baseline: "{baseline}",
                                        font_size: "12",
                                        style: "{label_style}",
                                        fill: "currentColor",
                                        "{label_text}"
                                    }
                                })
                            } else {
                                None
                            };

                            let inside_label_el = props.inside_label_source.map(|src| {
                                let label_text = format_label(src);
                                let (lx, ly, anchor, baseline) = match (orientation, is_negative) {
                                    (BarOrientation::Horizontal, false) => (
                                        bar.x + 8.0,
                                        bar.y + bar.height * 0.5,
                                        "start",
                                        "central",
                                    ),
                                    (BarOrientation::Horizontal, true) => (
                                        bar.x + bar.width - 8.0,
                                        bar.y + bar.height * 0.5,
                                        "end",
                                        "central",
                                    ),
                                    (BarOrientation::Vertical, false) => (
                                        bar.x + bar.width * 0.5,
                                        bar.y + 14.0,
                                        "middle",
                                        "central",
                                    ),
                                    (BarOrientation::Vertical, true) => (
                                        bar.x + bar.width * 0.5,
                                        bar.y + bar.height - 14.0,
                                        "middle",
                                        "central",
                                    ),
                                };
                                let inside_style = format!("color: {inside_label_color};");
                                rsx! {
                                    text {
                                        "data-chart-bar-inside-label": "",
                                        "data-series": "{bar.series_key}",
                                        "data-index": "{bar.row_index}",
                                        class: "cx-bar-inside-label",
                                        x: "{lx:.2}",
                                        y: "{ly:.2}",
                                        text_anchor: "{anchor}",
                                        dominant_baseline: "{baseline}",
                                        font_size: "12",
                                        style: "{inside_style}",
                                        fill: "currentColor",
                                        "{label_text}"
                                    }
                                }
                            });

                            rsx! {
                                g {
                                    key: "{key}",
                                    {inside_label_el}
                                    {label_el}
                                }
                            }
                        }
                    }
                }
            }
        };
    }

    rsx! {
        g {
            "data-chart-bars": "",
            class: "{group_class}",
            for bar in bars.iter() {
                if !bar.path.is_empty() {
                    {
                        let color = resolve_mark_color(
                            &bar.series_key,
                            bar.series_index,
                            bar.color.as_deref(),
                        );
                        let style = format!("color: {color};");
                        let base_opacity = resolve_series_opacity(
                            active_series.as_deref(),
                            &bar.series_key,
                            props.dimmed_opacity,
                        );
                        let is_active_bar = effective_active_index == Some(bar.row_index);
                        let fill_opacity = if is_active_bar {
                            props
                                .active_fill_opacity
                                .filter(|o| o.is_finite())
                                .map(|o| o.clamp(0.0, 1.0))
                                .unwrap_or(base_opacity)
                        } else {
                            base_opacity
                        };
                        let key = format!("bar-{}-{}", bar.series_index, bar.row_index);
                        let is_negative = bar.value < 0.0
                            || (bar.interval.0 < 0.0 && bar.interval.1 <= 0.0)
                            || bar.interval.1 < bar.interval.0;

                        let format_label = |src: BarLabelSource| -> String {
                            match src {
                                BarLabelSource::Value => {
                                    format_axis_tick(bar.value, &props.label_format)
                                }
                                BarLabelSource::Category => dataset
                                    .rows
                                    .get(bar.row_index)
                                    .map(|r| r.label.clone())
                                    .unwrap_or_default(),
                            }
                        };

                        let label_el = if props.show_labels {
                            let label_text = format_label(props.label_source);
                            let (lx, ly, anchor, baseline) = match (orientation, is_negative) {
                                (BarOrientation::Vertical, false) => (
                                    bar.x + bar.width * 0.5,
                                    bar.y - label_offset,
                                    "middle",
                                    "auto",
                                ),
                                (BarOrientation::Vertical, true) => (
                                    bar.x + bar.width * 0.5,
                                    bar.y + bar.height + label_offset + 10.0,
                                    "middle",
                                    "auto",
                                ),
                                (BarOrientation::Horizontal, false) => (
                                    bar.x + bar.width + label_offset,
                                    bar.y + bar.height * 0.5,
                                    "start",
                                    "central",
                                ),
                                (BarOrientation::Horizontal, true) => (
                                    bar.x - label_offset,
                                    bar.y + bar.height * 0.5,
                                    "end",
                                    "central",
                                ),
                            };
                            let effective_label_color = if let Some(ref explicit) = explicit_label_color {
                                explicit.as_str()
                            } else if props.label_inherit_bar_color {
                                color.as_str()
                            } else {
                                "var(--foreground, #111827)"
                            };
                            let label_style = format!("color: {effective_label_color};");
                            Some(rsx! {
                                text {
                                    "data-chart-bar-label": "",
                                    "data-series": "{bar.series_key}",
                                    "data-index": "{bar.row_index}",
                                    class: "cx-bar-label",
                                    x: "{lx:.2}",
                                    y: "{ly:.2}",
                                    text_anchor: "{anchor}",
                                    dominant_baseline: "{baseline}",
                                    font_size: "12",
                                    style: "{label_style}",
                                    fill: "currentColor",
                                    "{label_text}"
                                }
                            })
                        } else {
                            None
                        };

                        let inside_label_el = props.inside_label_source.map(|src| {
                            let label_text = format_label(src);
                            let (lx, ly, anchor, baseline) = match (orientation, is_negative) {
                                (BarOrientation::Horizontal, false) => (
                                    bar.x + 8.0,
                                    bar.y + bar.height * 0.5,
                                    "start",
                                    "central",
                                ),
                                (BarOrientation::Horizontal, true) => (
                                    bar.x + bar.width - 8.0,
                                    bar.y + bar.height * 0.5,
                                    "end",
                                    "central",
                                ),
                                (BarOrientation::Vertical, false) => (
                                    bar.x + bar.width * 0.5,
                                    bar.y + 14.0,
                                    "middle",
                                    "central",
                                ),
                                (BarOrientation::Vertical, true) => (
                                    bar.x + bar.width * 0.5,
                                    bar.y + bar.height - 14.0,
                                    "middle",
                                    "central",
                                ),
                            };
                            let inside_style = format!("color: {inside_label_color};");
                            rsx! {
                                text {
                                    "data-chart-bar-inside-label": "",
                                    "data-series": "{bar.series_key}",
                                    "data-index": "{bar.row_index}",
                                    class: "cx-bar-inside-label",
                                    x: "{lx:.2}",
                                    y: "{ly:.2}",
                                    text_anchor: "{anchor}",
                                    dominant_baseline: "{baseline}",
                                    font_size: "12",
                                    style: "{inside_style}",
                                    fill: "currentColor",
                                    "{label_text}"
                                }
                            }
                        });

                        let active_stroke_el = if is_active_bar {
                            active_stroke_width.map(|sw| {
                                let dasharray = props
                                    .active_stroke_dasharray
                                    .as_deref()
                                    .unwrap_or("");
                                let dashoffset = props
                                    .active_stroke_dashoffset
                                    .filter(|v| v.is_finite())
                                    .map(|v| format!("{v}"))
                                    .unwrap_or_default();
                                rsx! {
                                    path {
                                        "data-chart-bar-active-stroke": "",
                                        "data-series": "{bar.series_key}",
                                        "data-index": "{bar.row_index}",
                                        class: "cx-bar-active-stroke",
                                        d: "{bar.path}",
                                        style: "{style}",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "{sw}",
                                        stroke_dasharray: if !dasharray.is_empty() { "{dasharray}" },
                                        stroke_dashoffset: if !dashoffset.is_empty() { "{dashoffset}" },
                                        stroke_linejoin: "round",
                                    }
                                }
                            })
                        } else {
                            None
                        };

                        rsx! {
                            g {
                                key: "{key}",
                                path {
                                    "data-chart-bar": "",
                                    "data-series": "{bar.series_key}",
                                    "data-index": "{bar.row_index}",
                                    "data-active": if is_active_bar { "true" } else { "false" },
                                    "data-negative": if is_negative { "true" } else { "false" },
                                    class: "cx-bar",
                                    d: "{bar.path}",
                                    style: "{style}",
                                    fill: "currentColor",
                                    fill_opacity: "{fill_opacity}",
                                }
                                {active_stroke_el}
                                {inside_label_el}
                                {label_el}
                            }
                        }
                    }
                }
            }
        }
    }
}
