//! `<Pie>` and `<Arc>` polar SVG mark primitives powered by
//! [`chartcore::compute_pie_slices`], [`chartcore::build_arc_path`], and
//! [`chartcore::arc_centroid`].

use chartcore::{
    ArcParams, ChartConfig, PieLayoutParams, PieSort, arc_outer_label_point, build_arc_path,
    chart_series_color_var, compute_pie_slices, sanitize_css_value,
};
use dioxus::prelude::*;

use crate::context::{resolve_polar_dataset, use_chart};
use crate::primitives::axis::{AxisTickFormat, format_axis_tick};
use crate::primitives::marks::{DEFAULT_DIMMED_OPACITY, merge_class};

/// Placement strategy for pie/donut slice labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PieLabelPosition {
    /// Place labels at each slice's interior centroid.
    #[default]
    Inside,
    /// Place labels outside the outer radius along each slice's midpoint ray.
    Outside,
}

/// Source text rendered for pie/donut slice labels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PieLabelSource {
    /// Render the formatted numeric value.
    #[default]
    Value,
    /// Render the datum's raw category label (`slice.label`).
    Category,
    /// Look up the display label in [`ChartConfig`] (falling back to `slice.label`).
    ConfigLabel,
}

/// Configuration for a secondary concentric ring rendered by [`crate::charts::PieChart`].
#[derive(Clone, Debug, PartialEq)]
pub struct PieSecondaryRing {
    /// Dataset value key for this ring's slices.
    pub value_key: String,
    /// Inner radius in CSS pixels.
    pub inner_radius: f64,
    /// Outer radius in CSS pixels.
    pub outer_radius: f64,
    /// Optional Blitz-safe dual-`currentColor` separator stroke width.
    pub stroke_width: Option<f64>,
    /// Optional separator stroke CSS color (defaults to `"var(--background, #ffffff)"`).
    pub stroke_color: Option<String>,
    /// Angular padding between adjacent slices in degrees.
    pub pad_angle: f64,
    /// Corner radius applied to each slice in CSS pixels.
    pub corner_radius: f64,
    /// Start angle in degrees (`0.0` = 12 o'clock, clockwise).
    pub start_angle: f64,
    /// End angle in degrees (`360.0` = full circle).
    pub end_angle: f64,
}

impl Default for PieSecondaryRing {
    fn default() -> Self {
        Self {
            value_key: String::new(),
            inner_radius: 0.0,
            outer_radius: 100.0,
            stroke_width: None,
            stroke_color: None,
            pad_angle: 0.0,
            corner_radius: 0.0,
            start_angle: 0.0,
            end_angle: 360.0,
        }
    }
}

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
        && config.get(rk).is_some_and(|c| c.color.is_some())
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
    /// Optional controlled active slice index (takes precedence over `ctx.active_index()`).
    #[props(default)]
    pub active_index: Option<usize>,
    /// Optional detached outer halo ring `(inner_offset, outer_offset)` around the active slice,
    /// measured relative to base `outer_radius` (not expanded `outer_radius + active_outer_radius_offset`).
    #[props(default)]
    pub active_ring_offsets: Option<(f64, f64)>,
    /// Optional Blitz-safe sibling stroke width in CSS pixels (`None` omits stroke `<path>`).
    #[props(default)]
    pub stroke_width: Option<f64>,
    /// Optional stroke CSS color when `stroke_width > 0.0` (defaults to `"var(--background, #ffffff)"`).
    #[props(default, into)]
    pub stroke_color: Option<String>,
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
    /// Renders slice labels when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Placement strategy for slice labels (`Inside` or `Outside`).
    #[props(default)]
    pub label_position: PieLabelPosition,
    /// Source text for slice labels (`Value`, `Category`, or `ConfigLabel`).
    #[props(default)]
    pub label_source: PieLabelSource,
    /// Optional radial offset in CSS pixels for `PieLabelPosition::Outside` (defaults to `14.0`).
    #[props(default)]
    pub label_offset: Option<f64>,
    /// Optional connector line length in CSS pixels beyond `outer_radius`
    /// (defaults to `label_offset` when `None`).
    #[props(default)]
    pub label_line_length: Option<f64>,
    /// Renders a connector line from slice outer edge to outside label when `true`.
    #[props(default)]
    pub show_label_line: bool,
    /// Optional CSS color for slice labels (defaults to `"var(--foreground, #111827)"`).
    #[props(default, into)]
    pub label_color: Option<String>,
    /// Formatting applied to slice value labels when `show_labels == true`.
    #[props(default)]
    pub label_format: AxisTickFormat,
    /// Opacity applied to non-active slices when another slice is active (default `1.0`).
    #[props(default = 1.0)]
    pub dimmed_opacity: f64,
    /// When `true`, renders ONLY slice labels and connector lines inside
    /// `<g data-chart-pie-labels>` without slice paths, strokes, halos, or
    /// `data-chart-pie` wrapper.
    #[props(default)]
    pub labels_only: bool,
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
    if dataset.is_empty() || (props.labels_only && !props.show_labels) {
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

    let active_index = props.active_index.or_else(|| ctx.active_index());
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

    // Paint non-active slices first and active slice (+ detached halo) last so
    // expanded active sectors are never occluded by siblings.
    let mut ordered_indices: Vec<usize> = Vec::with_capacity(slices.len());
    for (i, s) in slices.iter().enumerate() {
        if !s.is_active {
            ordered_indices.push(i);
        }
    }
    for (i, s) in slices.iter().enumerate() {
        if s.is_active {
            ordered_indices.push(i);
        }
    }

    let dimmed = if props.dimmed_opacity.is_finite() {
        props.dimmed_opacity.clamp(0.0, 1.0)
    } else {
        DEFAULT_DIMMED_OPACITY
    };
    let stroke_width = props.stroke_width.filter(|w| w.is_finite() && *w > 0.0);
    let stroke_color = props
        .stroke_color
        .as_deref()
        .and_then(sanitize_css_value)
        .unwrap_or_else(|| "var(--background, #ffffff)".to_owned());
    let stroke_style = format!("color: {stroke_color};");
    let label_color = props
        .label_color
        .as_deref()
        .and_then(sanitize_css_value)
        .unwrap_or_else(|| "var(--foreground, #111827)".to_owned());
    let label_style = format!("color: {label_color};");
    let outside_offset = props
        .label_offset
        .filter(|v| v.is_finite())
        .unwrap_or(14.0);
    let line_len = props
        .label_line_length
        .filter(|v| v.is_finite())
        .unwrap_or(outside_offset);
    let group_class = merge_class("cx-pie", props.class.as_deref());

    if props.labels_only {
        let label_group_class = merge_class("cx-pie-labels", props.class.as_deref());
        return rsx! {
            g {
                "data-chart-pie-labels": "",
                "data-value-key": "{value_key}",
                class: "{label_group_class}",
                for slice_pos in ordered_indices {
                    {
                        let slice = &slices[slice_pos];
                        if slice.path.is_empty() {
                            rsx! {}
                        } else {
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
                            let label_text = match props.label_source {
                                PieLabelSource::Value => {
                                    format_axis_tick(slice.value, &props.label_format)
                                }
                                PieLabelSource::Category => slice.label.clone(),
                                PieLabelSource::ConfigLabel => config
                                    .get(&slice.label)
                                    .or_else(|| config.get(&slice.label.to_ascii_lowercase()))
                                    .filter(|c| !c.label.is_empty())
                                    .map(|c| c.label.clone())
                                    .unwrap_or_else(|| slice.label.clone()),
                            };
                            let (lx, ly, anchor, line_pts) = match props.label_position {
                                PieLabelPosition::Inside => {
                                    (slice.centroid.0, slice.centroid.1, "middle", None)
                                }
                                PieLabelPosition::Outside => {
                                    let arc_params = ArcParams {
                                        cx,
                                        cy,
                                        inner_radius: slice.inner_radius,
                                        outer_radius: slice.outer_radius,
                                        start_angle: slice.start_angle,
                                        end_angle: slice.end_angle,
                                        pad_angle: slice.pad_angle,
                                        pad_radius: None,
                                        corner_radius: props.corner_radius,
                                    };
                                    let (edge_pt, label_pt, text_anchor) =
                                        arc_outer_label_point(arc_params, outside_offset);
                                    let line_end =
                                        if (line_len - outside_offset).abs() < f64::EPSILON {
                                            label_pt
                                        } else {
                                            let (_, end_pt, _) =
                                                arc_outer_label_point(arc_params, line_len);
                                            end_pt
                                        };
                                    (
                                        label_pt.0,
                                        label_pt.1,
                                        text_anchor.as_svg_attr(),
                                        props.show_label_line.then_some((edge_pt, line_end)),
                                    )
                                }
                            };
                            rsx! {
                                g {
                                    key: "slice-label-{value_key}-{slice.index}",
                                    if let Some(((x1, y1), (x2, y2))) = line_pts {
                                        line {
                                            "data-chart-pie-label-line": "",
                                            "data-index": "{slice.index}",
                                            class: "cx-pie-label-line",
                                            x1: "{x1:.2}",
                                            y1: "{y1:.2}",
                                            x2: "{x2:.2}",
                                            y2: "{y2:.2}",
                                            style: "{style}",
                                            stroke: "currentColor",
                                            stroke_width: "1",
                                        }
                                    }
                                    text {
                                        "data-chart-pie-label": "",
                                        "data-index": "{slice.index}",
                                        class: "cx-pie-label",
                                        x: "{lx:.2}",
                                        y: "{ly:.2}",
                                        text_anchor: "{anchor}",
                                        dominant_baseline: "central",
                                        font_size: "12",
                                        style: "{label_style}",
                                        fill: "currentColor",
                                        "{label_text}"
                                    }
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
            "data-chart-pie": "",
            "data-value-key": "{value_key}",
            class: "{group_class}",
            for slice_pos in ordered_indices {
                {
                    let slice = &slices[slice_pos];
                    if slice.path.is_empty() {
                        rsx! {}
                    } else {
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

                        let halo_d = if slice.is_active
                            && let Some((inner_off, outer_off)) = props.active_ring_offsets
                            && inner_off.is_finite()
                            && outer_off.is_finite()
                        {
                            let r_in = (outer_radius + inner_off).max(0.0);
                            let r_out = (outer_radius + outer_off).max(r_in);
                            if r_out > r_in {
                                build_arc_path(ArcParams {
                                    cx,
                                    cy,
                                    inner_radius: r_in,
                                    outer_radius: r_out,
                                    start_angle: slice.start_angle,
                                    end_angle: slice.end_angle,
                                    pad_angle: slice.pad_angle,
                                    pad_radius: None,
                                    corner_radius: props.corner_radius,
                                })
                            } else {
                                String::new()
                            }
                        } else {
                            String::new()
                        };

                        let label_text = match props.label_source {
                            PieLabelSource::Value => {
                                format_axis_tick(slice.value, &props.label_format)
                            }
                            PieLabelSource::Category => slice.label.clone(),
                            PieLabelSource::ConfigLabel => config
                                .get(&slice.label)
                                .or_else(|| config.get(&slice.label.to_ascii_lowercase()))
                                .filter(|c| !c.label.is_empty())
                                .map(|c| c.label.clone())
                                .unwrap_or_else(|| slice.label.clone()),
                        };

                        let (lx, ly, anchor, line_pts) = match props.label_position {
                            PieLabelPosition::Inside => {
                                (slice.centroid.0, slice.centroid.1, "middle", None)
                            }
                            PieLabelPosition::Outside => {
                                let arc_params = ArcParams {
                                    cx,
                                    cy,
                                    inner_radius: slice.inner_radius,
                                    outer_radius: slice.outer_radius,
                                    start_angle: slice.start_angle,
                                    end_angle: slice.end_angle,
                                    pad_angle: slice.pad_angle,
                                    pad_radius: None,
                                    corner_radius: props.corner_radius,
                                };
                                let (edge_pt, label_pt, text_anchor) =
                                    arc_outer_label_point(arc_params, outside_offset);
                                let line_end =
                                    if (line_len - outside_offset).abs() < f64::EPSILON {
                                        label_pt
                                    } else {
                                        let (_, end_pt, _) =
                                            arc_outer_label_point(arc_params, line_len);
                                        end_pt
                                    };
                                (
                                    label_pt.0,
                                    label_pt.1,
                                    text_anchor.as_svg_attr(),
                                    props.show_label_line.then_some((edge_pt, line_end)),
                                )
                            }
                        };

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
                                    stroke: "none",
                                }
                                if let Some(sw) = stroke_width {
                                    path {
                                        "data-chart-pie-slice-stroke": "",
                                        "data-index": "{slice.index}",
                                        class: "cx-pie-slice-stroke",
                                        d: "{slice.path}",
                                        style: "{stroke_style}",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "{sw}",
                                        stroke_linejoin: "round",
                                    }
                                }
                                if !halo_d.is_empty() {
                                    path {
                                        "data-chart-pie-active-halo": "",
                                        "data-index": "{slice.index}",
                                        class: "cx-pie-active-halo",
                                        d: "{halo_d}",
                                        style: "{style}",
                                        fill: "currentColor",
                                        fill_opacity: "{opacity}",
                                        stroke: "none",
                                    }
                                }
                                if props.show_labels {
                                    if let Some(((x1, y1), (x2, y2))) = line_pts {
                                        line {
                                            "data-chart-pie-label-line": "",
                                            "data-index": "{slice.index}",
                                            class: "cx-pie-label-line",
                                            x1: "{x1:.2}",
                                            y1: "{y1:.2}",
                                            x2: "{x2:.2}",
                                            y2: "{y2:.2}",
                                            style: "{style}",
                                            stroke: "currentColor",
                                            stroke_width: "1",
                                        }
                                    }
                                    text {
                                        "data-chart-pie-label": "",
                                        "data-index": "{slice.index}",
                                        class: "cx-pie-label",
                                        x: "{lx:.2}",
                                        y: "{ly:.2}",
                                        text_anchor: "{anchor}",
                                        dominant_baseline: "central",
                                        font_size: "12",
                                        style: "{label_style}",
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
    /// When `true`, renders ONLY the background track `<path data-chart-arc-track>`
    /// without the filled arc, sibling stroke, or `<g data-chart-arc>` wrapper.
    #[props(default)]
    pub track_only: bool,
    /// Track start angle in degrees; defaults to `start_angle_deg`.
    #[props(default)]
    pub track_start_angle_deg: Option<f64>,
    /// Track end angle in degrees; defaults to `start_angle_deg + 360.0`.
    #[props(default)]
    pub track_end_angle_deg: Option<f64>,
    /// Track CSS color (default `"var(--muted, #e5e7eb)"`).
    #[props(default = "var(--muted, #e5e7eb)".to_owned(), into)]
    pub track_color: String,
    /// Track fill opacity (default `1.0`).
    #[props(default = 1.0)]
    pub track_opacity: f64,
    /// Optional explicit track inner radius; defaults to `inner_radius`.
    #[props(default)]
    pub track_inner_radius: Option<f64>,
    /// Optional explicit track outer radius; defaults to `outer_radius`.
    #[props(default)]
    pub track_outer_radius: Option<f64>,
    /// Optional Blitz-safe sibling stroke width in CSS pixels (`None` omits stroke `<path>`).
    #[props(default)]
    pub stroke_width: Option<f64>,
    /// Optional stroke CSS color when `stroke_width > 0.0` (defaults to `"var(--background, #ffffff)"`).
    #[props(default, into)]
    pub stroke_color: Option<String>,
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

    let track_d = if props.show_track || props.track_only {
        let ts = props
            .track_start_angle_deg
            .unwrap_or(props.start_angle_deg)
            .to_radians();
        let te = props
            .track_end_angle_deg
            .unwrap_or(props.start_angle_deg + 360.0)
            .to_radians();
        let track_r_in = props
            .track_inner_radius
            .filter(|v| v.is_finite())
            .unwrap_or(props.inner_radius)
            .max(0.0);
        let track_r_out = props
            .track_outer_radius
            .filter(|v| v.is_finite())
            .unwrap_or(props.outer_radius)
            .max(0.0);
        build_arc_path(ArcParams {
            cx,
            cy,
            inner_radius: track_r_in,
            outer_radius: track_r_out,
            start_angle: ts,
            end_angle: te,
            pad_angle: 0.0,
            pad_radius: None,
            corner_radius: props.corner_radius,
        })
    } else {
        String::new()
    };

    let track_color =
        sanitize_css_value(&props.track_color).unwrap_or_else(|| "var(--muted, #e5e7eb)".to_owned());
    let track_style = format!("color: {track_color};");
    let track_opacity = if props.track_opacity.is_finite() {
        props.track_opacity.clamp(0.0, 1.0)
    } else {
        1.0
    };

    if props.track_only {
        if track_d.is_empty() {
            return rsx! {};
        }
        return rsx! {
            path {
                "data-chart-arc-track": "",
                class: "cx-arc-track",
                d: "{track_d}",
                style: "{track_style}",
                fill: "currentColor",
                fill_opacity: "{track_opacity}",
                stroke: "none",
            }
        };
    }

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

    let color = sanitize_css_value(&props.color).unwrap_or_else(|| "var(--chart-1)".to_owned());
    let arc_style = format!("color: {color};");
    let stroke_width = props.stroke_width.filter(|w| w.is_finite() && *w > 0.0);
    let stroke_color = props
        .stroke_color
        .as_deref()
        .and_then(sanitize_css_value)
        .unwrap_or_else(|| "var(--background, #ffffff)".to_owned());
    let stroke_style = format!("color: {stroke_color};");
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
                    stroke: "none",
                }
            }
            if !arc_d.is_empty() {
                path {
                    "data-chart-arc-fill": "",
                    class: "cx-arc-fill",
                    d: "{arc_d}",
                    style: "{arc_style}",
                    fill: "currentColor",
                    stroke: "none",
                }
                if let Some(sw) = stroke_width {
                    path {
                        "data-chart-arc-stroke": "",
                        class: "cx-arc-stroke",
                        d: "{arc_d}",
                        style: "{stroke_style}",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "{sw}",
                        stroke_linejoin: "round",
                    }
                }
            }
        }
    }
}
