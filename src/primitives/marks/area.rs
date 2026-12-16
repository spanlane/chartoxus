//! `<Area>` SVG mark primitive powered by [`chartcore::compute_stack`],
//! [`chartcore::build_area_path`], and [`chartcore::build_line_path`].
//!
//! Enforces the Blitz Native gradient invariant by emitting
//! [`SeriesLinearGradient`] inside `<defs>` with `style="color: ...;"` and
//! `stop-color="currentColor"`.

use chartcore::{CurveKind, StackMode, build_area_path, build_line_path, compute_stack};
use dioxus::prelude::*;

use crate::context::use_chart;
use crate::primitives::marks::{
    DEFAULT_BAND_PADDING_INNER, DEFAULT_BAND_PADDING_OUTER, DEFAULT_DIMMED_OPACITY,
    cartesian_point, merge_class, resolve_category_coord, resolve_mark_color,
    resolve_mark_series_keys, resolve_series_opacity,
};
use crate::primitives::svg::SeriesLinearGradient;

/// Properties for the [`Area`] SVG mark primitive.
#[derive(Props, Clone, PartialEq)]
pub struct AreaProps {
    /// Optional explicit subset/order of series keys; defaults to `ctx.series_keys()`.
    #[props(default)]
    pub series_keys: Option<Vec<String>>,
    /// Optional stacking mode override; defaults to `ctx.stack_mode`.
    #[props(default)]
    pub stack_mode: Option<StackMode>,
    /// Curve interpolation algorithm (default [`CurveKind::MonotoneX`]).
    #[props(default = CurveKind::MonotoneX)]
    pub curve: CurveKind,
    /// When `true` (default), fills each area using a chart-scoped
    /// [`SeriesLinearGradient`] (`fill="url(#...)"`). When `false`, uses a
    /// solid `fill="currentColor"` with `fill_opacity`.
    #[props(default = true)]
    pub gradient: bool,
    /// Start stop opacity for gradient fills (default `0.8`).
    #[props(default = 0.8)]
    pub top_opacity: f64,
    /// End stop opacity for gradient fills (default `0.1`).
    #[props(default = 0.1)]
    pub bottom_opacity: f64,
    /// Fill opacity used when `gradient == false` (default `0.4`).
    #[props(default = 0.4)]
    pub fill_opacity: f64,
    /// Optional fill opacity override applied to gradient fills (`gradient == true`).
    /// Defaults to `1.0` so gradient stop opacities are not double-attenuated.
    #[props(default)]
    pub gradient_fill_opacity: Option<f64>,
    /// Optional per-series fill opacity overrides `(series_key, opacity)`.
    #[props(default)]
    pub series_fill_opacities: Option<Vec<(String, f64)>>,
    /// Top-edge stroke width in CSS pixels (default `1.0`). Set `0.0` to hide stroke.
    #[props(default = 1.0)]
    pub stroke_width: f64,
    /// Renders a dot marker at every defined top-edge vertex when `true` (default `false`).
    #[props(default)]
    pub show_dots: bool,
    /// Radius of vertex dots in CSS pixels (default `3.5`).
    #[props(default = 3.5)]
    pub dot_radius: f64,
    /// Renders a single active vertex dot at `ctx.active_index()` when `true` (default `true`).
    #[props(default = true)]
    pub show_active_dot: bool,
    /// Renders a translucent outer halo ring around the active dot when `true` (default `false`).
    #[props(default)]
    pub show_active_halo: bool,
    /// When `true`, renders ONLY the active dot/halo layer inside
    /// `<g data-chart-area-active>` without gradient `<defs>`, area fill/stroke,
    /// static dots, or `data-chart-areas` wrapper.
    #[props(default)]
    pub active_dot_only: bool,
    /// When `true`, aligns category coordinates with `<Bars>` band centers.
    #[props(default)]
    pub band_aligned: bool,
    /// Opacity applied to non-active series when another series is focused (default `0.25`).
    #[props(default = DEFAULT_DIMMED_OPACITY)]
    pub dimmed_opacity: f64,
    /// Additional CSS classes appended to `"cx-areas"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// SVG area mark primitive supporting stacked, 100% expand, diverging,
/// gradient (`stop-color="currentColor"`), and solid fills.
#[component]
pub fn Area(props: AreaProps) -> Element {
    let ctx = use_chart();
    let dataset = ctx.dataset.read();
    let series_keys = resolve_mark_series_keys(&ctx, props.series_keys.as_deref());
    if dataset.is_empty() || series_keys.is_empty() {
        return rsx! {};
    }

    let orientation = *ctx.orientation.read();
    let stack_mode = props.stack_mode.unwrap_or_else(|| *ctx.stack_mode.read());
    let active_series = ctx.active_series();
    let active_index = ctx.active_index();
    if props.active_dot_only
        && (active_index.is_none() || (!props.show_active_dot && !props.show_active_halo))
    {
        return rsx! {};
    }
    let value_scale = ctx.linear_value_scale();

    let band_scale = props
        .band_aligned
        .then(|| ctx.category_band_scale(DEFAULT_BAND_PADDING_INNER, DEFAULT_BAND_PADDING_OUTER));
    let point_scale = (!props.band_aligned).then(|| ctx.category_point_scale(0.0));

    let stack = compute_stack(&dataset, &series_keys, stack_mode);
    let fill_opacity = if props.fill_opacity.is_finite() {
        props.fill_opacity.clamp(0.0, 1.0)
    } else {
        0.4
    };
    let stroke_width = if props.stroke_width.is_finite() && props.stroke_width >= 0.0 {
        props.stroke_width
    } else {
        1.0
    };
    let grad_fill_opacity = props
        .gradient_fill_opacity
        .filter(|o| o.is_finite())
        .map(|o| o.clamp(0.0, 1.0));
    let dot_r = if props.dot_radius.is_finite() && props.dot_radius > 0.0 {
        props.dot_radius
    } else {
        3.5
    };
    let halo_outer_r = dot_r + 4.0;
    let halo_inner_r = dot_r + 1.0;

    let group_class = merge_class("cx-areas", props.class.as_deref());
    let horizontal_grad = orientation == chartcore::BarOrientation::Horizontal;

    let series_entries: Vec<(usize, String, String, String)> = series_keys
        .iter()
        .enumerate()
        .map(|(idx, key)| {
            let color = resolve_mark_color(key, idx, None);
            let grad_id = ctx.gradient_id(key, idx);
            (idx, key.clone(), color, grad_id)
        })
        .collect();

    if props.active_dot_only {
        let active_group_class = merge_class("cx-area-active", props.class.as_deref());
        let Some(act_idx) = active_index else {
            return rsx! {};
        };
        return rsx! {
            g {
                "data-chart-area-active": "",
                class: "{active_group_class}",
                for (series_idx, series_key, color, _grad_id) in series_entries.iter() {
                    {
                        let cat = resolve_category_coord(
                            act_idx,
                            band_scale.as_ref(),
                            point_scale.as_ref(),
                        );
                        let interval = stack.interval(series_key, act_idx);
                        if let (Some(cat_coord), Some((_, y1))) = (cat, interval)
                            && let Some((ax, ay)) =
                                cartesian_point(orientation, cat_coord, y1, &value_scale)
                            && ax.is_finite()
                            && ay.is_finite()
                        {
                            let style = format!("color: {color};");
                            let opacity = resolve_series_opacity(
                                active_series.as_deref(),
                                series_key,
                                props.dimmed_opacity,
                            );
                            let dom_key = format!("area-active-{series_idx}-{series_key}");
                            rsx! {
                                g {
                                    key: "{dom_key}",
                                    style: "{style}",
                                    opacity: "{opacity}",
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
                                                r: "{halo_inner_r:.2}",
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
                                            r: "{halo_inner_r:.2}",
                                            fill: "currentColor",
                                            stroke: "none",
                                        }
                                    }
                                }
                            }
                        } else {
                            rsx! {}
                        }
                    }
                }
            }
        };
    }

    rsx! {
        g {
            "data-chart-areas": "",
            class: "{group_class}",
            if props.gradient && !props.active_dot_only {
                defs {
                    for (idx, _key, color, grad_id) in series_entries.iter() {
                        SeriesLinearGradient {
                            key: "grad-{idx}-{grad_id}",
                            id: grad_id.clone(),
                            color: color.clone(),
                            top_opacity: props.top_opacity,
                            bottom_opacity: props.bottom_opacity,
                            horizontal: horizontal_grad,
                        }
                    }
                }
            }
            for (series_idx, series_key, color, grad_id) in series_entries.iter() {
                {
                    let mut top_pts: Vec<(f64, f64)> = Vec::with_capacity(dataset.len());
                    let mut base_pts: Vec<(f64, f64)> = Vec::with_capacity(dataset.len());

                    for row_idx in 0..dataset.len() {
                        let cat = resolve_category_coord(
                            row_idx,
                            band_scale.as_ref(),
                            point_scale.as_ref(),
                        );
                        let interval = stack.interval(series_key, row_idx);
                        if let (Some(cat_coord), Some((y0, y1))) = (cat, interval)
                            && let (Some(base_pt), Some(top_pt)) = (
                                cartesian_point(orientation, cat_coord, y0, &value_scale),
                                cartesian_point(orientation, cat_coord, y1, &value_scale),
                            )
                        {
                            base_pts.push(base_pt);
                            top_pts.push(top_pt);
                        } else {
                            base_pts.push((f64::NAN, f64::NAN));
                            top_pts.push((f64::NAN, f64::NAN));
                        }
                    }

                    let area_d = build_area_path(&top_pts, &base_pts, props.curve);
                    let line_d = build_line_path(&top_pts, props.curve);
                    let style = format!("color: {color};");
                    let opacity = resolve_series_opacity(
                        active_series.as_deref(),
                        series_key,
                        props.dimmed_opacity,
                    );
                    let area_fill = if props.gradient {
                        format!("url(#{grad_id})")
                    } else {
                        "currentColor".to_owned()
                    };
                    let per_series_opacity = props
                        .series_fill_opacities
                        .as_deref()
                        .and_then(|list| {
                            list.iter()
                                .find(|(k, _)| k == series_key)
                                .map(|(_, o)| *o)
                        })
                        .filter(|o| o.is_finite())
                        .map(|o| o.clamp(0.0, 1.0));
                    let effective_fill_opacity = if props.gradient {
                        per_series_opacity.or(grad_fill_opacity).unwrap_or(1.0)
                    } else {
                        per_series_opacity.unwrap_or(fill_opacity)
                    };
                    let area_fill_opacity = format!("{effective_fill_opacity}");
                    let dom_key = format!("area-{series_idx}-{series_key}");

                    rsx! {
                        g {
                            key: "{dom_key}",
                            "data-chart-area": "",
                            "data-series": "{series_key}",
                            class: "cx-area",
                            style: "{style}",
                            opacity: "{opacity}",
                            if !area_d.is_empty() {
                                path {
                                    "data-chart-area-fill": "",
                                    "data-series": "{series_key}",
                                    class: "cx-area-fill",
                                    d: "{area_d}",
                                    fill: "{area_fill}",
                                    fill_opacity: "{area_fill_opacity}",
                                    stroke: "none",
                                }
                            }
                            if stroke_width > 0.0 && !line_d.is_empty() {
                                path {
                                    "data-chart-area-stroke": "",
                                    "data-series": "{series_key}",
                                    class: "cx-area-stroke",
                                    d: "{line_d}",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "{stroke_width}",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                }
                            }
                            if props.show_dots {
                                for (row_idx, &(px, py)) in top_pts.iter().enumerate() {
                                    if px.is_finite() && py.is_finite() {
                                        circle {
                                            key: "area-dot-{series_idx}-{row_idx}",
                                            "data-chart-dot": "",
                                            "data-series": "{series_key}",
                                            "data-index": "{row_idx}",
                                            class: "cx-area-dot",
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
                                    if let Some(&(ax, ay)) = top_pts.get(act_idx) {
                                        if ax.is_finite() && ay.is_finite() {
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
                                                        r: "{halo_inner_r:.2}",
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
                                                    r: "{halo_inner_r:.2}",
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
}
