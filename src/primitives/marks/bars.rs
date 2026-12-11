//! `<Bars>` SVG mark primitive supporting vertical & horizontal layouts,
//! grouped/stacked/expand/diverging bars, directional rounded corners,
//! per-datum color overrides, active-series opacity dimming, and value labels.

use chartcore::{BarLayoutParams, BarOrientation, StackMode, compute_bars};
use dioxus::prelude::*;

use crate::context::use_chart;
use crate::primitives::axis::{AxisTickFormat, format_axis_tick};
use crate::primitives::marks::{
    DEFAULT_BAND_PADDING_INNER, DEFAULT_BAND_PADDING_OUTER, DEFAULT_DIMMED_OPACITY, merge_class,
    resolve_mark_color, resolve_mark_series_keys, resolve_series_opacity,
};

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
    /// Renders numeric value labels next to each bar when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Formatting applied to bar value labels when `show_labels == true`.
    #[props(default)]
    pub label_format: AxisTickFormat,
    /// Pixel offset between a bar's outer edge and its value label (default `6.0`).
    #[props(default = 6.0)]
    pub label_offset: f64,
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

    let bars = compute_bars(&dataset, &series_keys, &band_scale, &value_scale, &params);
    let group_class = merge_class("cx-bars", props.class.as_deref());
    let label_offset = if props.label_offset.is_finite() {
        props.label_offset
    } else {
        6.0
    };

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
                        let opacity = resolve_series_opacity(
                            active_series.as_deref(),
                            &bar.series_key,
                            props.dimmed_opacity,
                        );
                        let is_active_bar = active_index == Some(bar.row_index);
                        let key = format!("bar-{}-{}", bar.series_index, bar.row_index);
                        let is_negative = bar.value < 0.0
                            || (bar.interval.0 < 0.0 && bar.interval.1 <= 0.0)
                            || bar.interval.1 < bar.interval.0;

                        let label_el = if props.show_labels {
                            let label_text = format_axis_tick(bar.value, &props.label_format);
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
                                    font_size: "11",
                                    style: "color: var(--foreground, #111827);",
                                    fill: "currentColor",
                                    "{label_text}"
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
                                    fill_opacity: "{opacity}",
                                }
                                {label_el}
                            }
                        }
                    }
                }
            }
        }
    }
}
