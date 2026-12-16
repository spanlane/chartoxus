//! High-level [`RadialChart`] composed from `<Chart>`, `<Svg>`, `<Arc>`,
//! `<PointerOverlay spec: PointerHitSpec::PolarRadial { ... }>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{
    ChartConfig, ChartDatum, Padding, RadialLayoutParams, build_radial_label_arc_path,
    compute_exact_nice_ticks, compute_radial_bars, compute_stacked_radial_bars,
    format_chart_number, polar_deg_to_cartesian, sanitize_css_ident, sanitize_css_value, ticks,
};
use dioxus::prelude::*;

use crate::charts::{
    chart_class, dataset_from_prop, resolve_polar_datum_color, with_default_slot,
};
use crate::context::{DEFAULT_INITIAL_DIMENSION, resolve_polar_dataset, use_chart};
use crate::primitives::{
    Arc, Chart, KeyboardHitLayer, KeyboardHitTarget, PointerHitSpec, PointerOverlay, Svg,
    TooltipAnchor,
};

/// Properties for the high-level [`RadialChart`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RadialChartProps {
    /// Optional dataset rows; when empty, adopts the outer [`crate::ChartContext`] dataset.
    #[props(default)]
    pub data: Vec<ChartDatum>,
    /// Optional ordered list of series keys for multi-series stacked radial bars.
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
    /// Value key extracted from each datum; defaults to first series key or `"value"`.
    #[props(default, into)]
    pub value_key: Option<String>,
    /// Optional explicit domain maximum; inferred from data when `None`.
    #[props(default)]
    pub max_value: Option<f64>,
    /// When `true` and `max_value` is `None` (non-stacked multi-datum rings),
    /// computes a nice domain maximum via [`chartcore::compute_exact_nice_ticks`].
    #[props(default)]
    pub nice_domain: bool,
    /// Inner radius of the innermost ring in CSS pixels (default `44.0`).
    #[props(default = 44.0)]
    pub inner_radius: f64,
    /// Outer radius of the outermost ring in CSS pixels (default `104.0`).
    #[props(default = 104.0)]
    pub outer_radius: f64,
    /// Start angle in degrees (`0.0` = 12 o'clock, clockwise; default `0.0`).
    #[props(default = 0.0)]
    pub start_angle: f64,
    /// End angle in degrees (`360.0` = full circle; e.g. `-90.0..90.0` for semicircle).
    #[props(default = 360.0)]
    pub end_angle: f64,
    /// Optional corner radius applied to radial arcs (defaults to `0.0`).
    #[props(default)]
    pub corner_radius: Option<f64>,
    /// Optional radial pixel gap between concentric rings (defaults to `0.0`
    /// when `bar_category_gap > 0.0`, otherwise `4.0`).
    #[props(default)]
    pub ring_gap: Option<f64>,
    /// Symmetric inner/outer radial band inset ratio per ring slot
    /// (Recharts `barCategoryGap`, default `0.10`).
    #[props(default = 0.10)]
    pub bar_category_gap: f64,
    /// Optional Blitz-safe sibling stroke width in CSS pixels.
    #[props(default)]
    pub stroke_width: Option<f64>,
    /// Optional sibling stroke CSS color when `stroke_width > 0.0`.
    #[props(default, into)]
    pub stroke_color: Option<String>,
    /// Optional explicit track inner radius forwarded to `<Arc>`.
    #[props(default)]
    pub track_inner_radius: Option<f64>,
    /// Optional explicit track outer radius forwarded to `<Arc>`.
    #[props(default)]
    pub track_outer_radius: Option<f64>,
    /// When `true`, renders the background track as a complete 360-degree ring
    /// (`0.0..360.0`) behind partial gauges.
    #[props(default)]
    pub full_track: bool,
    /// Renders concentric circular polar grid rings when `true` (default `false`).
    #[props(default)]
    pub show_grid: bool,
    /// Renders radial grid spokes when `show_grid == true` (default `true`).
    #[props(default = true)]
    pub show_grid_spokes: bool,
    /// Optional explicit number of evenly spaced radial grid spokes emitted when
    /// `show_grid && show_grid_spokes`. When `None` (default), non-stacked charts
    /// derive spoke angles from `chartcore::ticks(0.0, domain_max, 10)` mapped
    /// across `[start_angle, end_angle]`, falling back to 4 cardinal spokes.
    #[props(default)]
    pub grid_spoke_count: Option<usize>,
    /// Optional stroke opacity applied to radial grid rings and spokes.
    #[props(default)]
    pub grid_stroke_opacity: Option<f64>,
    /// Optional explicit radii for concentric radial grid rings.
    #[props(default)]
    pub grid_radii: Option<Vec<f64>>,
    /// Renders curved `<textPath>` labels along each radial ring when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
    /// Optional CSS color for curved radial labels (defaults to `"var(--background, #ffffff)"`).
    #[props(default, into)]
    pub label_color: Option<String>,
    /// Optional extra CSS classes merged with `"cx-radial-label"`.
    #[props(default, into)]
    pub label_class: Option<String>,
    /// Optional font size in CSS pixels for curved radial labels (defaults to `12.0`).
    #[props(default)]
    pub label_font_size: Option<f64>,
    /// Optional `startOffset` attribute on `<textPath>` (defaults to `"2%"`).
    #[props(default, into)]
    pub label_start_offset: Option<String>,
    /// Renders an underlying background track arc for each ring/gauge when `true` (default `true`).
    #[props(default = true)]
    pub show_track: bool,
    /// When `true`, stacks all datums end-to-end along a single radial gauge ring (default `false`).
    #[props(default)]
    pub stacked: bool,
    /// When `true`, hit-tests the full background track sweep; when `false` (default),
    /// hit-testing is strictly bounded to the filled arc sweep (Defect #5).
    #[props(default)]
    pub hit_track: bool,
    /// Custom SVG elements rendered inside `<Svg>` below the radial `<Arc>` marks.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above the radial `<Arc>` marks
    /// (for example, `<CenterLabel>`).
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Enables the dual-host CSS entry transition on the marks layer (default `true`).
    #[props(default = true)]
    pub animate: bool,
    /// Optional tooltip content rendered inside `<TooltipAnchor>`.
    #[props(default, into)]
    pub tooltip: Option<Element>,
    /// Additional CSS classes appended to `"cx-radial-chart"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML global attributes forwarded to `<Chart>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct RadialChartBodyProps {
    series: Vec<String>,
    value_key: Option<String>,
    max_value: Option<f64>,
    nice_domain: bool,
    inner_radius: f64,
    outer_radius: f64,
    start_angle: f64,
    end_angle: f64,
    corner_radius: Option<f64>,
    ring_gap: Option<f64>,
    bar_category_gap: f64,
    stroke_width: Option<f64>,
    stroke_color: Option<String>,
    track_inner_radius: Option<f64>,
    track_outer_radius: Option<f64>,
    full_track: bool,
    show_grid: bool,
    show_grid_spokes: bool,
    grid_spoke_count: Option<usize>,
    grid_stroke_opacity: Option<f64>,
    grid_radii: Option<Vec<f64>>,
    show_labels: bool,
    label_color: Option<String>,
    label_class: Option<String>,
    label_font_size: Option<f64>,
    label_start_offset: Option<String>,
    show_track: bool,
    stacked: bool,
    hit_track: bool,
    below_marks: Element,
    above_marks: Element,
    animate: bool,
    tooltip: Option<Element>,
}

fn radial_entry_animation(start_angle: f64, end_angle: f64) -> &'static str {
    if !start_angle.is_finite() || !end_angle.is_finite() || end_angle >= start_angle {
        return "reveal-radial";
    }
    let norm = start_angle.rem_euclid(360.0);
    if (135.0..225.0).contains(&norm) {
        return "reveal-radial-ccw-bottom";
    }
    let span = (start_angle - end_angle).abs();
    if span <= 105.0 {
        "reveal-radial-ccw-100"
    } else if span <= 185.0 {
        "reveal-radial-ccw-180"
    } else if span <= 255.0 {
        "reveal-radial-ccw-250"
    } else {
        "reveal-radial-ccw"
    }
}

fn angular_distance_deg(a: f64, b: f64) -> f64 {
    let diff = (a - b).rem_euclid(360.0);
    diff.min(360.0 - diff)
}

#[component]
fn RadialChartBody(props: RadialChartBodyProps) -> Element {
    let ctx = use_chart();
    let (w, h) = *ctx.canvas_size.read();
    let cx = w * 0.5;
    let cy = h * 0.5;
    let fallback_keys = ctx.series_keys();

    let corner_radius = props
        .corner_radius
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(0.0);
    let bar_category_gap = if props.bar_category_gap.is_finite() {
        props.bar_category_gap.clamp(0.0, 0.49)
    } else {
        0.0
    };
    let ring_gap = match props.ring_gap.filter(|v| v.is_finite() && *v >= 0.0) {
        Some(gap) => gap,
        None if bar_category_gap > 0.0 => 0.0,
        None => 4.0,
    };
    let chart_id = sanitize_css_ident(&ctx.id.read());

    let (bars, bar_colors, is_multi_series_stacked, effective_domain_max) = {
        let dataset = ctx.dataset.read();
        let config = ctx.config.read();
        let multi_series_stacked = props.stacked
            && (!props.series.is_empty()
                || (props.value_key.is_none()
                    && dataset.len() == 1
                    && dataset.rows[0].values.len() > 1));

        if multi_series_stacked {
            let keys = if !props.series.is_empty() {
                props.series.clone()
            } else {
                fallback_keys.clone()
            };
            let params = RadialLayoutParams {
                cx,
                cy,
                inner_radius: props.inner_radius.max(0.0),
                outer_radius: props.outer_radius.max(props.inner_radius + 1.0),
                start_angle_deg: props.start_angle,
                end_angle_deg: props.end_angle,
                corner_radius,
                ring_gap,
                bar_category_gap,
                max_value: props.max_value,
                stacked: true,
            };
            let computed = compute_stacked_radial_bars(&dataset, &keys, &params);
            let colors: Vec<String> = computed
                .iter()
                .enumerate()
                .map(|(idx, b)| {
                    resolve_polar_datum_color(
                        &config,
                        &b.label,
                        Some(b.series_key.as_str()),
                        idx,
                        None,
                    )
                })
                .collect();
            (computed, colors, true, 0.0)
        } else {
            let (polar_dataset, value_key) =
                resolve_polar_dataset(&dataset, props.value_key.as_deref(), &fallback_keys);
            let raw_max = polar_dataset
                .rows
                .iter()
                .filter_map(|r| r.try_value_for(&value_key))
                .filter(|v| v.is_finite() && *v > 0.0)
                .fold(0.0_f64, f64::max);
            let effective_max = if props.max_value.is_some() {
                props.max_value
            } else if !props.stacked && props.nice_domain && polar_dataset.len() > 1 {
                if raw_max > 0.0 {
                    compute_exact_nice_ticks(0.0, raw_max, 5).last().copied()
                } else {
                    None
                }
            } else {
                None
            };
            let domain_max = effective_max
                .filter(|v| v.is_finite() && *v > 0.0)
                .unwrap_or(raw_max);
            let computed = compute_radial_bars(
                &polar_dataset,
                &value_key,
                &RadialLayoutParams {
                    cx,
                    cy,
                    inner_radius: props.inner_radius.max(0.0),
                    outer_radius: props.outer_radius.max(props.inner_radius + 1.0),
                    start_angle_deg: props.start_angle,
                    end_angle_deg: props.end_angle,
                    corner_radius,
                    ring_gap,
                    bar_category_gap,
                    max_value: effective_max,
                    stacked: props.stacked,
                },
            );
            let colors: Vec<String> = computed
                .iter()
                .map(|b| {
                    let row_key = dataset
                        .rows
                        .get(b.row_index)
                        .and_then(|r| r.values.first().map(|(k, _)| k.as_str()));
                    resolve_polar_datum_color(
                        &config,
                        &b.label,
                        row_key,
                        b.row_index,
                        b.color.as_deref(),
                    )
                })
                .collect();
            (computed, colors, false, domain_max)
        }
    };

    let kb_targets: Vec<KeyboardHitTarget> = if is_multi_series_stacked {
        let dataset = ctx.dataset.read();
        let config = ctx.config.read();
        let mut seen_rows: Vec<usize> = Vec::new();
        let mut targets = Vec::new();
        for b in &bars {
            if seen_rows.contains(&b.row_index) {
                continue;
            }
            seen_rows.push(b.row_index);
            let (ax, ay) = b.centroid;
            let mut parts = Vec::new();
            for seg in bars.iter().filter(|seg| seg.row_index == b.row_index) {
                let name = config
                    .get(&seg.series_key)
                    .filter(|c| !c.label.is_empty())
                    .map(|c| c.label.as_str())
                    .unwrap_or(seg.series_key.as_str());
                parts.push(format!("{name}: {}", format_chart_number(seg.value)));
            }
            let row_label = dataset
                .rows
                .get(b.row_index)
                .map(|r| r.label.as_str())
                .unwrap_or(b.label.as_str());
            let label = if parts.is_empty() {
                row_label.to_owned()
            } else {
                format!("{row_label}: {}", parts.join(", "))
            };
            targets.push(KeyboardHitTarget {
                datum_index: b.row_index,
                series_key: None,
                label,
                x: (ax - 12.0).max(0.0),
                y: (ay - 12.0).max(0.0),
                width: 24.0,
                height: 24.0,
                anchor_x: ax,
                anchor_y: ay,
            });
        }
        targets
    } else {
        bars.iter()
            .map(|b| {
                let (ax, ay) = b.centroid;
                KeyboardHitTarget {
                    datum_index: b.row_index,
                    series_key: None,
                    label: format!("{}: {}", b.label, format_chart_number(b.value)),
                    x: (ax - 12.0).max(0.0),
                    y: (ay - 12.0).max(0.0),
                    width: 24.0,
                    height: 24.0,
                    anchor_x: ax,
                    anchor_y: ay,
                }
            })
            .collect()
    };

    let hit_spec = PointerHitSpec::PolarRadial {
        cx,
        cy,
        bars: bars.clone(),
        hit_track: props.hit_track,
    };

    let label_arcs: Vec<(String, String, String)> = if props.show_labels {
        bars.iter()
            .enumerate()
            .filter_map(|(idx, bar)| {
                let mid_r = (bar.inner_radius + bar.outer_radius) * 0.5;
                let d = build_radial_label_arc_path(
                    cx,
                    cy,
                    mid_r,
                    bar.track_start_angle,
                    bar.track_end_angle,
                );
                if d.is_empty() {
                    None
                } else {
                    let path_id = format!("cx-radial-label-{chart_id}-{idx}");
                    Some((path_id, d, bar.label.clone()))
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    let grid_radii: Vec<f64> = if props.show_grid {
        if let Some(ref explicit) = props.grid_radii {
            let mut radii: Vec<f64> = explicit
                .iter()
                .copied()
                .filter(|r| r.is_finite() && *r > 0.0)
                .collect();
            radii.sort_by(|a, b| a.total_cmp(b));
            radii.dedup_by(|a, b| (*a - *b).abs() < 0.5);
            radii
        } else {
            let mut radii = Vec::new();
            for bar in &bars {
                let mid = (bar.inner_radius + bar.outer_radius) * 0.5;
                if mid.is_finite() && mid > 0.0 {
                    radii.push(mid);
                }
            }
            radii.sort_by(|a, b| a.total_cmp(b));
            radii.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
            radii
        }
    } else {
        Vec::new()
    };

    let grid_spokes: Vec<(f64, f64, f64, f64)> = if props.show_grid && props.show_grid_spokes {
        let spoke_inner_r = props.inner_radius.max(0.0);
        let spoke_outer_r = props.outer_radius.max(spoke_inner_r + 1.0);
        if spoke_outer_r.is_finite() && spoke_outer_r > 0.0 {
            let angles: Vec<f64> = match props.grid_spoke_count {
                Some(0) => Vec::new(),
                Some(n) => {
                    let step = 360.0 / n as f64;
                    (0..n).map(|i| props.start_angle + i as f64 * step).collect()
                }
                None => {
                    let mut derived = Vec::new();
                    if !props.stacked
                        && effective_domain_max.is_finite()
                        && effective_domain_max > 0.0
                        && props.start_angle.is_finite()
                        && props.end_angle.is_finite()
                    {
                        let sweep = props.end_angle - props.start_angle;
                        for t in ticks(0.0, effective_domain_max, 10) {
                            let angle = props.start_angle + (t / effective_domain_max) * sweep;
                            if !derived
                                .iter()
                                .any(|&existing| angular_distance_deg(existing, angle) < 0.5)
                            {
                                derived.push(angle);
                            }
                        }
                    }
                    if derived.is_empty() {
                        (0..4).map(|i| props.start_angle + i as f64 * 90.0).collect()
                    } else {
                        derived
                    }
                }
            };
            angles
                .into_iter()
                .map(|angle| {
                    let (x1, y1) = polar_deg_to_cartesian(cx, cy, spoke_inner_r, angle);
                    let (x2, y2) = polar_deg_to_cartesian(cx, cy, spoke_outer_r, angle);
                    (x1, y1, x2, y2)
                })
                .collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    let grid_stroke_opacity = props
        .grid_stroke_opacity
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 1.0));
    let label_color = props
        .label_color
        .as_deref()
        .and_then(sanitize_css_value)
        .unwrap_or_else(|| "var(--background, #ffffff)".to_owned());
    let label_style = format!("color: {label_color};");
    let label_class = match props.label_class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-radial-label {extra}"),
        _ => "cx-radial-label".to_owned(),
    };
    let label_font_size = props
        .label_font_size
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(12.0);
    let label_start_offset = props
        .label_start_offset
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("2%");

    let default_anchors = hit_spec.datum_anchors(&ctx.layout.read());
    let has_above_marks = props.above_marks != VNode::empty();

    rsx! {
        Svg {
            if props.show_grid && (!grid_radii.is_empty() || !grid_spokes.is_empty()) {
                g {
                    "data-chart-radial-grid": "",
                    class: "cx-radial-grid",
                    for (g_idx, r) in grid_radii.iter().enumerate() {
                        circle {
                            key: "radial-grid-{g_idx}",
                            "data-chart-radial-grid-ring": "",
                            cx: "{cx:.2}",
                            cy: "{cy:.2}",
                            r: "{r:.2}",
                            fill: "none",
                            style: "color: var(--border, #d1d5db);",
                            stroke: "currentColor",
                            stroke_width: "1",
                            stroke_opacity: grid_stroke_opacity.map(|o| format!("{o}")),
                        }
                    }
                    for (s_idx, &(x1, y1, x2, y2)) in grid_spokes.iter().enumerate() {
                        line {
                            key: "radial-grid-spoke-{s_idx}",
                            "data-chart-radial-grid-spoke": "",
                            x1: "{x1:.2}",
                            y1: "{y1:.2}",
                            x2: "{x2:.2}",
                            y2: "{y2:.2}",
                            style: "color: var(--border, #d1d5db);",
                            stroke: "currentColor",
                            stroke_width: "1",
                            stroke_opacity: grid_stroke_opacity.map(|o| format!("{o}")),
                        }
                    }
                }
            }
            if props.show_track && !bars.is_empty() {
                g {
                    "data-chart-radial-tracks": "",
                    class: "cx-radial-tracks",
                    for (idx, bar) in bars.iter().enumerate() {
                        if !props.stacked || idx == 0 {
                            Arc {
                                key: "radial-track-{bar.row_index}-{idx}",
                                cx: Some(cx),
                                cy: Some(cy),
                                inner_radius: bar.inner_radius,
                                outer_radius: bar.outer_radius,
                                start_angle_deg: bar.start_angle.to_degrees(),
                                end_angle_deg: bar.end_angle.to_degrees(),
                                corner_radius,
                                show_track: true,
                                track_only: true,
                                track_start_angle_deg: Some(if props.full_track {
                                    0.0
                                } else {
                                    bar.track_start_angle.to_degrees()
                                }),
                                track_end_angle_deg: Some(if props.full_track {
                                    360.0
                                } else {
                                    bar.track_end_angle.to_degrees()
                                }),
                                track_inner_radius: props.track_inner_radius,
                                track_outer_radius: props.track_outer_radius,
                            }
                        }
                    }
                }
            }
            {props.below_marks}
        }
        Svg {
            marks_overlay: true,
            entry_animation: Some(radial_entry_animation(props.start_angle, props.end_angle)),
            animate: props.animate,
            g {
                "data-chart-radial": "",
                class: "cx-radial-bars",
                for (idx, bar) in bars.iter().enumerate() {
                    Arc {
                        key: "radial-{bar.row_index}-{idx}",
                        cx: Some(cx),
                        cy: Some(cy),
                        inner_radius: bar.inner_radius,
                        outer_radius: bar.outer_radius,
                        start_angle_deg: bar.start_angle.to_degrees(),
                        end_angle_deg: bar.end_angle.to_degrees(),
                        corner_radius,
                        color: bar_colors[idx].clone(),
                        show_track: false,
                        stroke_width: props.stroke_width,
                        stroke_color: props.stroke_color.clone(),
                    }
                }
            }
        }
        if has_above_marks {
            Svg {
                static_overlay: true,
                {props.above_marks}
            }
        }
        if !label_arcs.is_empty() {
            Svg {
                marks_overlay: true,
                entry_animation: Some("reveal-labels-1500"),
                animate: props.animate,
                defs {
                    for (path_id, d, _) in label_arcs.iter() {
                        path {
                            key: "radial-label-def-{path_id}",
                            id: "{path_id}",
                            d: "{d}",
                        }
                    }
                }
                g {
                    "data-chart-radial-labels": "",
                    class: "cx-radial-labels",
                    for (path_id, _, label) in label_arcs.iter() {
                        text {
                            key: "radial-label-text-{path_id}",
                            "data-chart-radial-label": "",
                            class: "{label_class}",
                            font_size: "{label_font_size}",
                            dominant_baseline: "central",
                            style: "{label_style}",
                            fill: "currentColor",
                            textPath {
                                "href": format!("#{path_id}"),
                                start_offset: "{label_start_offset}",
                                "{label}"
                            }
                        }
                    }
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

/// High-level concentric radial bar and partial/stacked gauge chart with
/// sweep-bounded hit-testing and `above_marks` center label support.
#[component]
pub fn RadialChart(props: RadialChartProps) -> Element {
    let dataset = dataset_from_prop(&props.data);
    let initial_dimension = props.initial_dimension.unwrap_or(DEFAULT_INITIAL_DIMENSION);
    let class = chart_class("cx-radial-chart", props.class.as_deref());

    rsx! {
        Chart {
            dataset,
            config: props.config,
            id: props.id,
            standalone: props.standalone,
            initial_dimension,
            padding: Some(Padding::new(0.0, 0.0, 0.0, 0.0)),
            show_x_axis: false,
            show_y_axis: false,
            class,
            attributes: with_default_slot(props.attributes, "chart-radial"),
            RadialChartBody {
                series: props.series,
                value_key: props.value_key,
                max_value: props.max_value,
                nice_domain: props.nice_domain,
                inner_radius: props.inner_radius,
                outer_radius: props.outer_radius,
                start_angle: props.start_angle,
                end_angle: props.end_angle,
                corner_radius: props.corner_radius,
                ring_gap: props.ring_gap,
                bar_category_gap: props.bar_category_gap,
                stroke_width: props.stroke_width,
                stroke_color: props.stroke_color,
                track_inner_radius: props.track_inner_radius,
                track_outer_radius: props.track_outer_radius,
                full_track: props.full_track,
                show_grid: props.show_grid,
                show_grid_spokes: props.show_grid_spokes,
                grid_spoke_count: props.grid_spoke_count,
                grid_stroke_opacity: props.grid_stroke_opacity,
                grid_radii: props.grid_radii,
                show_labels: props.show_labels,
                label_color: props.label_color,
                label_class: props.label_class,
                label_font_size: props.label_font_size,
                label_start_offset: props.label_start_offset,
                show_track: props.show_track,
                stacked: props.stacked,
                hit_track: props.hit_track,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                animate: props.animate,
                tooltip: props.tooltip,
            }
        }
    }
}
