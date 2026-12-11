//! `<Points>` standalone SVG point marker primitive.

use dioxus::prelude::*;

use crate::context::use_chart;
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
    /// When `true`, aligns category coordinates with `<Bars>` band centers.
    #[props(default)]
    pub band_aligned: bool,
    /// Renders a double-circle halo at `ctx.active_index()` when `true` (default `true`).
    #[props(default = true)]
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
    let halo_outer_r = radius + 4.0;
    let halo_inner_r = radius + 1.0;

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
                    let single_series = series_keys.len() == 1;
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
                                                let override_color = if single_series {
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
                                                        circle {
                                                            "data-chart-point": "",
                                                            "data-series": "{series_key}",
                                                            "data-index": "{row_idx}",
                                                            "data-active": if is_active { "true" } else { "false" },
                                                            class: "cx-point",
                                                            cx: "{px:.2}",
                                                            cy: "{py:.2}",
                                                            r: if props.show_active_halo && is_active {
                                                                format!("{halo_inner_r:.2}")
                                                            } else {
                                                                format!("{radius:.2}")
                                                            },
                                                            fill: "currentColor",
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
}
