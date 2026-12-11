//! `<Pie>` and `<Arc>` polar SVG mark primitives powered by
//! [`chartcore::compute_pie_slices`], [`chartcore::build_arc_path`], and
//! [`chartcore::arc_centroid`].

use chartcore::{
    ArcParams, ChartConfig, PieLayoutParams, PieSort, build_arc_path, chart_series_color_var,
    compute_pie_slices, sanitize_css_value,
};
use dioxus::prelude::*;

use crate::context::{resolve_polar_dataset, use_chart};
use crate::primitives::axis::{AxisTickFormat, format_axis_tick};
use crate::primitives::marks::{DEFAULT_DIMMED_OPACITY, merge_class};

/// Resolves a slice's CSS color, preferring:
/// 1. Explicit per-datum `slice.color`
/// 2. Matching `config` key (exact or ASCII-lowercased label)
/// 3. Positional `config` key when multi-key config is provided
/// 4. Fallback `var(--color-{label_lower}, var(--chart-{slot}))`.
#[must_use]
fn resolve_slice_color(
    config: &ChartConfig,
    label: &str,
    row_key: Option<&str>,
    row_index: usize,
    datum_color: Option<&str>,
) -> String {
    if let Some(raw) = datum_color
        && let Some(safe) = sanitize_css_value(raw)
    {
        return safe;
    }
    if let Some(rk) = row_key
        && config.get(rk).is_some()
    {
        return chart_series_color_var(rk, row_index);
    }
    if config.get(label).is_some() {
        return chart_series_color_var(label, row_index);
    }
    let lower = label.to_ascii_lowercase();
    if config.get(&lower).is_some() {
        return chart_series_color_var(&lower, row_index);
    }
    let keys = config.series_keys();
    if keys.len() > 1
        && let Some(key) = keys.get(row_index)
    {
        return chart_series_color_var(key, row_index);
    }
    chart_series_color_var(row_key.unwrap_or(&lower), row_index)
}

/// Properties for the [`Pie`] SVG mark primitive.
#[derive(Props, Clone, PartialEq)]
pub struct PieProps {
    /// Series value key read from each datum; defaults to the first series key
    /// in context or `"value"`.
    #[props(default, into)]
    pub value_key: Option<String>,
    /// Center X coordinate in CSS pixels; defaults to `canvas_width * 0.5`.
    #[props(default)]
    pub cx: Option<f64>,
    /// Center Y coordinate in CSS pixels; defaults to `canvas_height * 0.5`.
    #[props(default)]
    pub cy: Option<f64>,
    /// Inner radius (`0.0` for solid pie, `> 0.0` for donut or concentric ring).
    #[props(default = 0.0)]
    pub inner_radius: f64,
    /// Outer radius in CSS pixels; defaults to `(min(w, h) * 0.5 - 16.0).max(16.0)`.
    #[props(default)]
    pub outer_radius: Option<f64>,
    /// Extra outer radius added to the active slice when `ctx.active_index()` matches.
    #[props(default = 0.0)]
    pub active_outer_radius_offset: f64,
    /// Angular padding between adjacent slices in degrees (default `0.0`).
    #[props(default = 0.0)]
    pub pad_angle_deg: f64,
    /// Corner radius applied to each slice (default `0.0`).
    #[props(default = 0.0)]
    pub corner_radius: f64,
    /// Start angle in degrees (`0.0` = 12 o'clock, clockwise).
    #[props(default = 0.0)]
    pub start_angle_deg: f64,
    /// End angle in degrees (`360.0` = full circle).
    #[props(default = 360.0)]
    pub end_angle_deg: f64,
    /// Slice sorting order (default [`PieSort::None`]).
    #[props(default)]
    pub sort: PieSort,
    /// Renders slice labels at each slice centroid when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Formatting applied to slice value labels when `show_labels == true`.
    #[props(default)]
    pub label_format: AxisTickFormat,
    /// Opacity applied to non-active slices when another slice is active (default `1.0`).
    #[props(default = 1.0)]
    pub dimmed_opacity: f64,
    /// Additional CSS classes appended to `"cx-pie"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Pie / donut / concentric-ring SVG mark primitive powered by
/// [`chartcore::compute_pie_slices`].
///
/// Multiple `<Pie>` marks with distinct `inner_radius`/`outer_radius` and
/// `value_key` values compose cleanly inside a single `<Svg>`.
#[component]
pub fn Pie(props: PieProps) -> Element {
    let ctx = use_chart();
    let dataset = ctx.dataset.read();
    if dataset.is_empty() {
        return rsx! {};
    }

    let config = ctx.config.read();
    let (w, h) = *ctx.canvas_size.read();
    let cx = props.cx.filter(|v| v.is_finite()).unwrap_or(w * 0.5);
    let cy = props.cy.filter(|v| v.is_finite()).unwrap_or(h * 0.5);
    let outer_radius = props
        .outer_radius
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or_else(|| (w.min(h) * 0.5 - 16.0).max(16.0));

    let fallback_keys = ctx.series_keys();
    let (polar_dataset, value_key) =
        resolve_polar_dataset(&dataset, props.value_key.as_deref(), &fallback_keys);

    let active_index = ctx.active_index();
    let params = PieLayoutParams {
        cx,
        cy,
        inner_radius: props.inner_radius.max(0.0),
        outer_radius,
        start_angle_deg: props.start_angle_deg,
        end_angle_deg: props.end_angle_deg,
        pad_angle_deg: props.pad_angle_deg,
        corner_radius: props.corner_radius,
        sort: props.sort,
        active_index,
        active_outer_radius_offset: props.active_outer_radius_offset,
    };

    let slices = compute_pie_slices(&polar_dataset, &value_key, &params);
    if slices.is_empty() {
        return rsx! {};
    }

    let dimmed = if props.dimmed_opacity.is_finite() {
        props.dimmed_opacity.clamp(0.0, 1.0)
    } else {
        DEFAULT_DIMMED_OPACITY
    };
    let group_class = merge_class("cx-pie", props.class.as_deref());

    rsx! {
        g {
            "data-chart-pie": "",
            "data-value-key": "{value_key}",
            class: "{group_class}",
            for slice in slices.iter() {
                if !slice.path.is_empty() {
                    {
                        let row_key = dataset
                            .rows
                            .get(slice.index)
                            .and_then(|r| r.values.first().map(|(k, _)| k.as_str()));
                        let color = resolve_slice_color(
                            &config,
                            &slice.label,
                            row_key,
                            slice.index,
                            slice.color.as_deref(),
                        );
                        let style = format!("color: {color};");
                        let opacity = match active_index {
                            Some(act) if act != slice.index => dimmed,
                            _ => 1.0,
                        };
                        let (lx, ly) = slice.centroid;
                        let label_text = format_axis_tick(slice.value, &props.label_format);

                        rsx! {
                            g {
                                key: "slice-{value_key}-{slice.index}",
                                path {
                                    "data-chart-pie-slice": "",
                                    "data-index": "{slice.index}",
                                    "data-label": "{slice.label}",
                                    "data-active": if slice.is_active { "true" } else { "false" },
                                    "data-outer-radius": "{slice.outer_radius:.2}",
                                    class: "cx-pie-slice",
                                    d: "{slice.path}",
                                    style: "{style}",
                                    fill: "currentColor",
                                    fill_opacity: "{opacity}",
                                }
                                if props.show_labels {
                                    text {
                                        "data-chart-pie-label": "",
                                        "data-index": "{slice.index}",
                                        class: "cx-pie-label",
                                        x: "{lx:.2}",
                                        y: "{ly:.2}",
                                        text_anchor: "middle",
                                        dominant_baseline: "central",
                                        font_size: "11",
                                        style: "color: var(--foreground, #111827);",
                                        fill: "currentColor",
                                        "{label_text}"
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

/// Properties for the [`Arc`] single-arc SVG mark primitive.
#[derive(Props, Clone, PartialEq)]
pub struct ArcProps {
    /// Center X coordinate in CSS pixels; defaults to `canvas_width * 0.5`.
    #[props(default)]
    pub cx: Option<f64>,
    /// Center Y coordinate in CSS pixels; defaults to `canvas_height * 0.5`.
    #[props(default)]
    pub cy: Option<f64>,
    /// Inner radius in CSS pixels (default `50.0`).
    #[props(default = 50.0)]
    pub inner_radius: f64,
    /// Outer radius in CSS pixels (default `70.0`).
    #[props(default = 70.0)]
    pub outer_radius: f64,
    /// Start angle in degrees (`0.0` = 12 o'clock, clockwise).
    #[props(default = 0.0)]
    pub start_angle_deg: f64,
    /// End angle in degrees (`270.0` default).
    #[props(default = 270.0)]
    pub end_angle_deg: f64,
    /// Corner radius in CSS pixels (default `0.0`).
    #[props(default = 0.0)]
    pub corner_radius: f64,
    /// CSS color applied via `style="color: ...;"` + `fill="currentColor"`.
    #[props(default = "var(--chart-1)".to_owned(), into)]
    pub color: String,
    /// Renders an underlying background track arc when `true` (default `false`).
    #[props(default)]
    pub show_track: bool,
    /// Track start angle in degrees; defaults to `start_angle_deg`.
    #[props(default)]
    pub track_start_angle_deg: Option<f64>,
    /// Track end angle in degrees; defaults to `start_angle_deg + 360.0`.
    #[props(default)]
    pub track_end_angle_deg: Option<f64>,
    /// Track CSS color (default `"var(--muted, #e5e7eb)"`).
    #[props(default = "var(--muted, #e5e7eb)".to_owned(), into)]
    pub track_color: String,
    /// Track fill opacity (default `0.35`).
    #[props(default = 0.35)]
    pub track_opacity: f64,
    /// Additional CSS classes appended to `"cx-arc"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Single-arc SVG mark primitive with an optional background track arc.
#[component]
pub fn Arc(props: ArcProps) -> Element {
    let ctx = use_chart();
    let (w, h) = *ctx.canvas_size.read();
    let cx = props.cx.filter(|v| v.is_finite()).unwrap_or(w * 0.5);
    let cy = props.cy.filter(|v| v.is_finite()).unwrap_or(h * 0.5);

    let arc_d = build_arc_path(ArcParams {
        cx,
        cy,
        inner_radius: props.inner_radius.max(0.0),
        outer_radius: props.outer_radius.max(0.0),
        start_angle: props.start_angle_deg.to_radians(),
        end_angle: props.end_angle_deg.to_radians(),
        pad_angle: 0.0,
        pad_radius: None,
        corner_radius: props.corner_radius,
    });

    let track_d = if props.show_track {
        let ts = props
            .track_start_angle_deg
            .unwrap_or(props.start_angle_deg)
            .to_radians();
        let te = props
            .track_end_angle_deg
            .unwrap_or(props.start_angle_deg + 360.0)
            .to_radians();
        build_arc_path(ArcParams {
            cx,
            cy,
            inner_radius: props.inner_radius.max(0.0),
            outer_radius: props.outer_radius.max(0.0),
            start_angle: ts,
            end_angle: te,
            pad_angle: 0.0,
            pad_radius: None,
            corner_radius: props.corner_radius,
        })
    } else {
        String::new()
    };

    let color = sanitize_css_value(&props.color).unwrap_or_else(|| "var(--chart-1)".to_owned());
    let arc_style = format!("color: {color};");
    let track_color =
        sanitize_css_value(&props.track_color).unwrap_or_else(|| "var(--muted, #e5e7eb)".to_owned());
    let track_style = format!("color: {track_color};");
    let track_opacity = if props.track_opacity.is_finite() {
        props.track_opacity.clamp(0.0, 1.0)
    } else {
        0.35
    };
    let group_class = merge_class("cx-arc", props.class.as_deref());

    rsx! {
        g {
            "data-chart-arc": "",
            class: "{group_class}",
            if props.show_track && !track_d.is_empty() {
                path {
                    "data-chart-arc-track": "",
                    class: "cx-arc-track",
                    d: "{track_d}",
                    style: "{track_style}",
                    fill: "currentColor",
                    fill_opacity: "{track_opacity}",
                }
            }
            if !arc_d.is_empty() {
                path {
                    "data-chart-arc-fill": "",
                    class: "cx-arc-fill",
                    d: "{arc_d}",
                    style: "{arc_style}",
                    fill: "currentColor",
                }
            }
        }
    }
}
