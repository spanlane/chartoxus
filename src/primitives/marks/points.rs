//! `<Points>` standalone SVG point marker primitive.

use chartcore::{format_chart_number, sanitize_css_value};
use dioxus::prelude::*;

use crate::context::use_chart;
use crate::primitives::marks::bars::BarLabelSource;
use crate::primitives::marks::{
    DEFAULT_BAND_PADDING_INNER, DEFAULT_BAND_PADDING_OUTER, DEFAULT_DIMMED_OPACITY,
    cartesian_point, merge_class, resolve_category_coord, resolve_mark_color,
    resolve_mark_series_keys, resolve_series_opacity,
};

/// Properties for the [`Points`] SVG mark primitive.
#[derive(Props, Clone, PartialEq)]
pub struct PointsProps {
    /// Optional explicit subset/order of series keys; defaults to `ctx.series_keys()`.
    #[props(default)]
    pub series_keys: Option<Vec<String>>,
    /// Marker circle radius in CSS pixels (default `4.0`).
    #[props(default = 4.0)]
    pub radius: f64,
    /// Optional radius of the active (hovered/pinned) dot in CSS pixels
    /// (defaults to `radius + 1.0`).
    #[props(default)]
    pub active_dot_radius: Option<f64>,
    /// Optional stroke width applied to dot `<circle>` elements.
    #[props(default)]
    pub dot_stroke_width: Option<f64>,
    /// Optional CSS stroke color for dot `<circle>` elements when `dot_stroke_width > 0.0`.
    #[props(default, into)]
    pub dot_stroke_color: Option<String>,
    /// When `true`, aligns category coordinates with `<Bars>` band centers.
    #[props(default)]
    pub band_aligned: bool,
    /// Renders dot markers at each defined vertex when `true` (default `true`).
    #[props(default = true)]
    pub show_dots: bool,
    /// When `true`, uses per-datum `row.color` overrides even for multi-series datasets.
    #[props(default)]
    pub use_datum_colors: bool,
    /// Optional custom SVG dot renderer `(row_index, x, y, resolved_color) -> Element`.
    #[props(default)]
    pub dot_renderer: Option<Callback<(usize, f64, f64, String), Element>>,
    /// Renders value or category labels above each point when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Source for point labels when `show_labels == true` (default `Value`).
    #[props(default)]
    pub label_source: BarLabelSource,
    /// Optional vertical pixel offset above each point for its label (defaults to `12.0`).
    #[props(default)]
    pub label_offset: Option<f64>,
    /// Optional custom label text formatter `Callback<String, String>`.
    #[props(default)]
    pub label_format: Option<Callback<String, String>>,
    /// Highlights the active vertex dot at `ctx.active_index()` when `true` (default `true`).
    #[props(default = true)]
    pub show_active_dot: bool,
    /// Renders a translucent outer halo ring at `ctx.active_index()` when `true` (default `false`).
    #[props(default)]
    pub show_active_halo: bool,
    /// Opacity applied to non-active series when another series is focused (default `0.25`).
    #[props(default = DEFAULT_DIMMED_OPACITY)]
    pub dimmed_opacity: f64,
    /// Additional CSS classes appended to `"cx-points"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Standalone SVG point markers primitive.
#[component]
pub fn Points(props: PointsProps) -> Element {
    let ctx = use_chart();
    let dataset = ctx.dataset.read();
    let series_keys = resolve_mark_series_keys(&ctx, props.series_keys.as_deref());
    if dataset.is_empty() || series_keys.is_empty() {
        return rsx! {};
    }

    let orientation = *ctx.orientation.read();
    let active_series = ctx.active_series();
    let active_index = ctx.active_index();
    let value_scale = ctx.linear_value_scale();

    let band_scale = props
        .band_aligned
        .then(|| ctx.category_band_scale(DEFAULT_BAND_PADDING_INNER, DEFAULT_BAND_PADDING_OUTER));
    let point_scale = (!props.band_aligned).then(|| ctx.category_point_scale(0.0));

    let radius = if props.radius.is_finite() && props.radius > 0.0 {
        props.radius
    } else {
        4.0
    };
    let active_r = props
        .active_dot_radius
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(radius + 1.0);
    let halo_outer_r = active_r.max(radius) + 3.0;
    let dot_stroke_width = props.dot_stroke_width.filter(|v| v.is_finite() && *v > 0.0);
    let dot_stroke_color = props
        .dot_stroke_color
        .as_deref()
        .and_then(sanitize_css_value);
    let label_offset = props
        .label_offset
        .filter(|v| v.is_finite())
        .unwrap_or(12.0);

    let group_class = merge_class("cx-points", props.class.as_deref());

    rsx! {
        g {
            "data-chart-points": "",
            class: "{group_class}",
            for (series_idx, series_key) in series_keys.iter().enumerate() {
                {
                    let series_opacity = resolve_series_opacity(
                        active_series.as_deref(),
                        series_key,
                        props.dimmed_opacity,
                    );
                    let dom_key = format!("points-{series_idx}-{series_key}");

                    rsx! {
                        g {
                            key: "{dom_key}",
                            "data-chart-points-series": "",
                            "data-series": "{series_key}",
                            class: "cx-points-series",
                            opacity: "{series_opacity}",
                            for (row_idx, row) in dataset.rows.iter().enumerate() {
                                if let Some(val) = row.try_value_for(series_key) {
                                    if let Some(cat) = resolve_category_coord(
                                        row_idx,
                                        band_scale.as_ref(),
                                        point_scale.as_ref(),
                                    ) {
                                        if let Some((px, py)) = cartesian_point(
                                            orientation,
                                            cat,
                                            val,
                                            &value_scale,
                                        ) {
                                            {
                                                let override_color = if props.use_datum_colors {
                                                    row.color.as_deref()
                                                } else {
                                                    None
                                                };
                                                let color = resolve_mark_color(
                                                    series_key,
                                                    series_idx,
                                                    override_color,
                                                );
                                                let style = format!("color: {color};");
                                                let is_active = active_index == Some(row_idx);

                                                let custom_dot = if props.show_dots {
                                                    props
                                                        .dot_renderer
                                                        .map(|cb| cb.call((row_idx, px, py, color.clone())))
                                                } else {
                                                    None
                                                };

                                                let label_el = if props.show_labels {
                                                    let raw_label = match props.label_source {
                                                        BarLabelSource::Value => {
                                                            format_chart_number(val)
                                                        }
                                                        BarLabelSource::Category => {
                                                            row.label.clone()
                                                        }
                                                    };
                                                    let label_text = match props.label_format {
                                                        Some(cb) => cb.call(raw_label),
                                                        None => raw_label,
                                                    };
                                                    let ly = py - label_offset;
                                                    Some(rsx! {
                                                        text {
                                                            "data-chart-point-label": "",
                                                            "data-series": "{series_key}",
                                                            "data-index": "{row_idx}",
                                                            class: "cx-point-label",
                                                            x: "{px:.2}",
                                                            y: "{ly:.2}",
                                                            text_anchor: "middle",
                                                            font_size: "12",
                                                            style: "color: var(--foreground, #111827);",
                                                            fill: "currentColor",
                                                            "{label_text}"
                                                        }
                                                    })
                                                } else {
                                                    None
                                                };

                                                let show_active_marker = is_active
                                                    && (props.show_active_dot
                                                        || props.show_active_halo);
                                                let dot_circle_r = if show_active_marker {
                                                    active_r
                                                } else {
                                                    radius
                                                };
                                                let same_color_stroke = dot_stroke_width
                                                    .filter(|_| dot_stroke_color.is_none());
                                                let sibling_stroke = dot_stroke_width.and_then(
                                                    |sw| {
                                                        dot_stroke_color
                                                            .as_ref()
                                                            .map(|c| (sw, c.clone()))
                                                    },
                                                );

                                                rsx! {
                                                    g {
                                                        key: "pt-{series_idx}-{row_idx}",
                                                        style: "{style}",
                                                        if props.show_active_halo && is_active {
                                                            circle {
                                                                "data-chart-active-halo-ring": "",
                                                                "data-series": "{series_key}",
                                                                "data-index": "{row_idx}",
                                                                class: "cx-active-halo-ring",
                                                                cx: "{px:.2}",
                                                                cy: "{py:.2}",
                                                                r: "{halo_outer_r:.2}",
                                                                fill: "currentColor",
                                                                fill_opacity: "0.22",
                                                            }
                                                        }
                                                        if let Some(dot_el) = custom_dot {
                                                            {dot_el}
                                                            if show_active_marker {
                                                                circle {
                                                                    "data-chart-active-dot": "",
                                                                    "data-series": "{series_key}",
                                                                    "data-index": "{row_idx}",
                                                                    "data-active": "true",
                                                                    class: "cx-active-dot",
                                                                    cx: "{px:.2}",
                                                                    cy: "{py:.2}",
                                                                    r: "{active_r:.2}",
                                                                    fill: "currentColor",
                                                                    stroke: "none",
                                                                }
                                                            }
                                                        } else if props.show_dots {
                                                            circle {
                                                                "data-chart-point": "",
                                                                "data-chart-active-dot": show_active_marker.then_some(""),
                                                                "data-series": "{series_key}",
                                                                "data-index": "{row_idx}",
                                                                "data-active": if is_active { "true" } else { "false" },
                                                                class: "cx-point",
                                                                cx: "{px:.2}",
                                                                cy: "{py:.2}",
                                                                r: "{dot_circle_r:.2}",
                                                                fill: "currentColor",
                                                                stroke: if same_color_stroke.is_some() { "currentColor" } else { "none" },
                                                                stroke_width: same_color_stroke.map(|sw| format!("{sw}")),
                                                            }
                                                            if let Some((sw, sc)) = sibling_stroke {
                                                                circle {
                                                                    "data-chart-point-stroke": "",
                                                                    "data-series": "{series_key}",
                                                                    "data-index": "{row_idx}",
                                                                    class: "cx-point-stroke",
                                                                    cx: "{px:.2}",
                                                                    cy: "{py:.2}",
                                                                    r: "{dot_circle_r:.2}",
                                                                    fill: "none",
                                                                    style: "color: {sc};",
                                                                    stroke: "currentColor",
                                                                    stroke_width: "{sw}",
                                                                }
                                                            }
                                                        } else if show_active_marker {
                                                            circle {
                                                                "data-chart-active-dot": "",
                                                                "data-series": "{series_key}",
                                                                "data-index": "{row_idx}",
                                                                "data-active": "true",
                                                                class: "cx-active-dot",
                                                                cx: "{px:.2}",
                                                                cy: "{py:.2}",
                                                                r: "{active_r:.2}",
                                                                fill: "currentColor",
                                                                stroke: "none",
                                                            }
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
                    }
                }
            }
        }
    }
}
