//! High-level [`RadialChart`] composed from `<Chart>`, `<Svg>`, `<Arc>`,
//! `<PointerOverlay spec: PointerHitSpec::PolarRadial { ... }>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{
    ChartConfig, ChartDatum, Padding, RadialLayoutParams, build_radial_label_arc_path,
    compute_radial_bars, format_chart_number, sanitize_css_ident,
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
    /// Optional corner radius applied to radial arcs (defaults to `4.0`).
    #[props(default)]
    pub corner_radius: Option<f64>,
    /// Optional radial pixel gap between concentric rings (defaults to `4.0`).
    #[props(default)]
    pub ring_gap: Option<f64>,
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
    /// Renders concentric circular polar grid rings when `true` (default `false`).
    #[props(default)]
    pub show_grid: bool,
    /// Renders curved `<textPath>` labels along each radial ring when `true` (default `false`).
    #[props(default)]
    pub show_labels: bool,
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
    value_key: Option<String>,
    max_value: Option<f64>,
    inner_radius: f64,
    outer_radius: f64,
    start_angle: f64,
    end_angle: f64,
    corner_radius: Option<f64>,
    ring_gap: Option<f64>,
    stroke_width: Option<f64>,
    stroke_color: Option<String>,
    track_inner_radius: Option<f64>,
    track_outer_radius: Option<f64>,
    show_grid: bool,
    show_labels: bool,
    show_track: bool,
    stacked: bool,
    hit_track: bool,
    below_marks: Element,
    above_marks: Element,
    animate: bool,
    tooltip: Option<Element>,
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
        .unwrap_or(4.0);
    let ring_gap = props
        .ring_gap
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(4.0);
    let chart_id = sanitize_css_ident(&ctx.id.read());

    let (bars, bar_colors) = {
        let dataset = ctx.dataset.read();
        let config = ctx.config.read();
        let (polar_dataset, value_key) =
            resolve_polar_dataset(&dataset, props.value_key.as_deref(), &fallback_keys);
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
                max_value: props.max_value,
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
        (computed, colors)
    };

    let kb_targets: Vec<KeyboardHitTarget> = bars
        .iter()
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
        .collect();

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
        let mut radii = Vec::new();
        for bar in &bars {
            if bar.inner_radius.is_finite() && bar.inner_radius > 0.0 {
                radii.push(bar.inner_radius);
            }
            if bar.outer_radius.is_finite() && bar.outer_radius > 0.0 {
                radii.push(bar.outer_radius);
            }
        }
        radii.sort_by(|a, b| a.total_cmp(b));
        radii.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        radii
    } else {
        Vec::new()
    };

    rsx! {
        Svg {
            if props.show_grid && !grid_radii.is_empty() {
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
                        }
                    }
                }
            }
            {props.below_marks}
        }
        Svg {
            marks_overlay: true,
            entry_animation: Some("reveal-radial"),
            animate: props.animate,
            g {
                "data-chart-radial": "",
                class: "cx-radial-bars",
                for (idx, bar) in bars.iter().enumerate() {
                    Arc {
                        key: "radial-{bar.row_index}",
                        cx: Some(cx),
                        cy: Some(cy),
                        inner_radius: bar.inner_radius,
                        outer_radius: bar.outer_radius,
                        start_angle_deg: bar.start_angle.to_degrees(),
                        end_angle_deg: bar.end_angle.to_degrees(),
                        corner_radius,
                        color: bar_colors[idx].clone(),
                        show_track: props.show_track && (!props.stacked || idx == 0),
                        track_start_angle_deg: Some(bar.track_start_angle.to_degrees()),
                        track_end_angle_deg: Some(bar.track_end_angle.to_degrees()),
                        track_inner_radius: props.track_inner_radius,
                        track_outer_radius: props.track_outer_radius,
                        stroke_width: props.stroke_width,
                        stroke_color: props.stroke_color.clone(),
                    }
                }
            }
            if !label_arcs.is_empty() {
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
                            class: "cx-radial-label",
                            font_size: "12",
                            dominant_baseline: "central",
                            style: "color: var(--background, #ffffff);",
                            fill: "currentColor",
                            textPath {
                                "href": format!("#{path_id}"),
                                start_offset: "2%",
                                "{label}"
                            }
                        }
                    }
                }
            }
            {props.above_marks}
        }
        PointerOverlay { spec: hit_spec }
        KeyboardHitLayer { targets: kb_targets }
        if let Some(tooltip_el) = props.tooltip {
            TooltipAnchor {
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
                value_key: props.value_key,
                max_value: props.max_value,
                inner_radius: props.inner_radius,
                outer_radius: props.outer_radius,
                start_angle: props.start_angle,
                end_angle: props.end_angle,
                corner_radius: props.corner_radius,
                ring_gap: props.ring_gap,
                stroke_width: props.stroke_width,
                stroke_color: props.stroke_color,
                track_inner_radius: props.track_inner_radius,
                track_outer_radius: props.track_outer_radius,
                show_grid: props.show_grid,
                show_labels: props.show_labels,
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
