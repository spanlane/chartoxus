//! `<Spline>` SVG line mark primitive powered by
//! [`chartcore::build_segmented_line_path`], supporting all [`CurveKind`]
//! interpolators, defined-gap breaks, optional vertex dots, active double-halo
//! highlights, and `band_aligned` mode for Combo (`Bar + Line`) charts.

use chartcore::{CurveKind, build_segmented_line_path};
use dioxus::prelude::*;

use crate::context::use_chart;
use crate::primitives::marks::{
    DEFAULT_BAND_PADDING_INNER, DEFAULT_BAND_PADDING_OUTER, DEFAULT_DIMMED_OPACITY,
    cartesian_point, merge_class, resolve_category_coord, resolve_mark_color,
    resolve_mark_series_keys, resolve_series_opacity,
};

/// Properties for the [`Spline`] SVG mark primitive.
#[derive(Props, Clone, PartialEq)]
pub struct SplineProps {
    /// Optional explicit subset/order of series keys; defaults to `ctx.series_keys()`.
    #[props(default)]
    pub series_keys: Option<Vec<String>>,
    /// Curve interpolation algorithm (default [`CurveKind::MonotoneX`]).
    #[props(default = CurveKind::MonotoneX)]
    pub curve: CurveKind,
    /// Stroke width in CSS pixels (default `2.0`).
    #[props(default = 2.0)]
    pub stroke_width: f64,
    /// Renders a dot marker at every defined vertex when `true` (default `false`).
    #[props(default)]
    pub show_dots: bool,
    /// Radius of vertex dots in CSS pixels (default `3.5`).
    #[props(default = 3.5)]
    pub dot_radius: f64,
    /// Optional radius of the active (hovered/pinned) vertex dot in CSS pixels
    /// (defaults to `dot_radius + 1.0`).
    #[props(default)]
    pub active_dot_radius: Option<f64>,
    /// Renders a single active vertex dot at `ctx.active_index()` when `true` (default `true`).
    #[props(default = true)]
    pub show_active_dot: bool,
    /// Renders a translucent outer halo ring around the active dot when `true` (default `false`).
    #[props(default)]
    pub show_active_halo: bool,
    /// When `true`, aligns X/Y category coordinates with `<Bars>` band centers
    /// (`BandScale::center_index`) instead of `PointScale` endpoints.
    #[props(default)]
    pub band_aligned: bool,
    /// Opacity applied to non-active series when another series is focused (default `0.25`).
    #[props(default = DEFAULT_DIMMED_OPACITY)]
    pub dimmed_opacity: f64,
    /// Additional CSS classes appended to `"cx-splines"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// SVG line/spline mark primitive.
#[component]
pub fn Spline(props: SplineProps) -> Element {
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

    let stroke_width = if props.stroke_width.is_finite() && props.stroke_width > 0.0 {
        props.stroke_width
    } else {
        2.0
    };
    let dot_r = if props.dot_radius.is_finite() && props.dot_radius > 0.0 {
        props.dot_radius
    } else {
        3.5
    };
    let active_r = props
        .active_dot_radius
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(dot_r + 1.0);
    let halo_outer_r = active_r.max(dot_r) + 3.0;

    let group_class = merge_class("cx-splines", props.class.as_deref());

    rsx! {
        g {
            "data-chart-splines": "",
            class: "{group_class}",
            for (series_idx, series_key) in series_keys.iter().enumerate() {
                {
                    let points: Vec<Option<(f64, f64)>> = dataset
                        .rows
                        .iter()
                        .enumerate()
                        .map(|(row_idx, row)| {
                            let val = row.try_value_for(series_key)?;
                            let cat = resolve_category_coord(
                                row_idx,
                                band_scale.as_ref(),
                                point_scale.as_ref(),
                            )?;
                            cartesian_point(orientation, cat, val, &value_scale)
                        })
                        .collect();

                    let d = build_segmented_line_path(&points, props.curve);
                    let color = resolve_mark_color(series_key, series_idx, None);
                    let style = format!("color: {color};");
                    let opacity = resolve_series_opacity(
                        active_series.as_deref(),
                        series_key,
                        props.dimmed_opacity,
                    );
                    let series_dom_key = format!("spline-{series_idx}-{series_key}");

                    rsx! {
                        g {
                            key: "{series_dom_key}",
                            "data-chart-spline": "",
                            "data-series": "{series_key}",
                            class: "cx-spline",
                            style: "{style}",
                            opacity: "{opacity}",
                            if !d.is_empty() {
                                path {
                                    "data-chart-spline-path": "",
                                    "data-series": "{series_key}",
                                    class: "cx-spline-path",
                                    d: "{d}",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "{stroke_width}",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                }
                            }
                            if props.show_dots {
                                for (row_idx, pt_opt) in points.iter().enumerate() {
                                    if let Some((px, py)) = *pt_opt {
                                        circle {
                                            key: "dot-{series_idx}-{row_idx}",
                                            "data-chart-dot": "",
                                            "data-series": "{series_key}",
                                            "data-index": "{row_idx}",
                                            class: "cx-spline-dot",
                                            cx: "{px:.2}",
                                            cy: "{py:.2}",
                                            r: "{dot_r:.2}",
                                            fill: "currentColor",
                                        }
                                    }
                                }
                            }
                            if props.show_active_dot || props.show_active_halo {
                                if let Some(act_idx) = active_index {
                                    if let Some(Some((ax, ay))) = points.get(act_idx) {
                                        if props.show_active_halo {
                                            g {
                                                "data-chart-active-halo": "",
                                                "data-series": "{series_key}",
                                                "data-index": "{act_idx}",
                                                class: "cx-active-halo",
                                                circle {
                                                    "data-chart-active-halo-ring": "",
                                                    cx: "{ax:.2}",
                                                    cy: "{ay:.2}",
                                                    r: "{halo_outer_r:.2}",
                                                    fill: "currentColor",
                                                    fill_opacity: "0.22",
                                                }
                                                circle {
                                                    "data-chart-active-dot": "",
                                                    cx: "{ax:.2}",
                                                    cy: "{ay:.2}",
                                                    r: "{active_r:.2}",
                                                    fill: "currentColor",
                                                    stroke: "none",
                                                }
                                            }
                                        } else {
                                            circle {
                                                "data-chart-active-dot": "",
                                                "data-series": "{series_key}",
                                                "data-index": "{act_idx}",
                                                class: "cx-active-dot",
                                                cx: "{ax:.2}",
                                                cy: "{ay:.2}",
                                                r: "{active_r:.2}",
                                                fill: "currentColor",
                                                stroke: "none",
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
