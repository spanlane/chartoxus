//! High-level [`PieChart`] composed from `<Chart>`, `<Svg>`, `<Pie>`,
//! `<PointerOverlay spec: PointerHitSpec::PolarPie { ... }>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{
    ChartConfig, ChartDatum, Padding, PieLayoutParams, PieSliceGeometry, PieSort,
    compute_pie_slices, format_chart_number,
};
use dioxus::prelude::*;

use crate::charts::{chart_class, dataset_from_prop, with_default_slot};
use crate::context::{DEFAULT_INITIAL_DIMENSION, resolve_polar_dataset, use_chart};
use crate::primitives::{
    Chart, KeyboardHitLayer, KeyboardHitTarget, Pie, PieLabelPosition, PieLabelSource,
    PieSecondaryRing, PointerHitSpec, PointerOverlay, Svg, TooltipAnchor,
};

/// Properties for the high-level [`PieChart`] component.
#[derive(Props, Clone, PartialEq)]
pub struct PieChartProps {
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
    /// Inner radius in CSS pixels (`0.0` for solid pie, `> 0.0` for donut).
    #[props(default = 0.0)]
    pub inner_radius: f64,
    /// Outer radius in CSS pixels (default `100.0`).
    #[props(default = 100.0)]
    pub outer_radius: f64,
    /// Angular padding between adjacent slices in degrees (default `0.0`).
    #[props(default = 0.0)]
    pub pad_angle: f64,
    /// Corner radius applied to each slice in CSS pixels (default `0.0`).
    #[props(default = 0.0)]
    pub corner_radius: f64,
    /// Start angle in degrees (`0.0` = 12 o'clock, clockwise; default `0.0`).
    #[props(default = 0.0)]
    pub start_angle: f64,
    /// End angle in degrees (`360.0` = full circle; default `360.0`).
    #[props(default = 360.0)]
    pub end_angle: f64,
    /// Slice sorting strategy (default [`PieSort::None`]).
    #[props(default)]
    pub sort: PieSort,
    /// Extra outer radius added to the active slice (default `0.0`).
    #[props(default = 0.0)]
    pub active_outer_radius_offset: f64,
    /// Optional controlled active slice index.
    #[props(default)]
    pub active_index: Option<usize>,
    /// Optional detached outer halo ring `(inner_offset, outer_offset)` around the active slice,
    /// measured relative to base `outer_radius` (not expanded `outer_radius + active_outer_radius_offset`).
    #[props(default)]
    pub active_ring_offsets: Option<(f64, f64)>,
    /// Optional Blitz-safe dual-`currentColor` separator stroke width (`None` default).
    #[props(default)]
    pub stroke_width: Option<f64>,
    /// Optional separator stroke CSS color when `stroke_width > 0.0`.
    #[props(default, into)]
    pub stroke_color: Option<String>,
    /// Renders slice labels when `true` (default `true`).
    #[props(default = true)]
    pub show_labels: bool,
    /// Placement strategy for slice labels (`Inside` or `Outside`).
    #[props(default)]
    pub label_position: PieLabelPosition,
    /// Source text for slice labels (`Value`, `Category`, or `ConfigLabel`).
    #[props(default)]
    pub label_source: PieLabelSource,
    /// Optional radial offset in CSS pixels for outside slice labels.
    #[props(default)]
    pub label_offset: Option<f64>,
    /// Optional connector line length in CSS pixels beyond `outer_radius`
    /// (defaults to `label_offset` when `None`).
    #[props(default)]
    pub label_line_length: Option<f64>,
    /// Renders a connector line from slice outer edge to outside label when `true`.
    #[props(default)]
    pub show_label_line: bool,
    /// Optional CSS color for slice labels.
    #[props(default, into)]
    pub label_color: Option<String>,
    /// Optional secondary concentric rings rendered above the primary ring.
    #[props(default)]
    pub secondary_rings: Vec<PieSecondaryRing>,
    /// Custom SVG elements rendered inside `<Svg>` below `<Pie>`.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above `<Pie>` (for example, `<CenterLabel>`).
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Enables the dual-host CSS entry transition on the marks layer (default `true`).
    #[props(default = true)]
    pub animate: bool,
    /// Optional tooltip content rendered inside `<TooltipAnchor>`.
    #[props(default, into)]
    pub tooltip: Option<Element>,
    /// Additional CSS classes appended to `"cx-pie-chart"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML global attributes forwarded to `<Chart>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct PieChartBodyProps {
    value_key: Option<String>,
    inner_radius: f64,
    outer_radius: f64,
    pad_angle: f64,
    corner_radius: f64,
    start_angle: f64,
    end_angle: f64,
    sort: PieSort,
    active_outer_radius_offset: f64,
    active_index: Option<usize>,
    active_ring_offsets: Option<(f64, f64)>,
    stroke_width: Option<f64>,
    stroke_color: Option<String>,
    show_labels: bool,
    label_position: PieLabelPosition,
    label_source: PieLabelSource,
    label_offset: Option<f64>,
    label_line_length: Option<f64>,
    show_label_line: bool,
    label_color: Option<String>,
    secondary_rings: Vec<PieSecondaryRing>,
    below_marks: Element,
    above_marks: Element,
    animate: bool,
    tooltip: Option<Element>,
}

fn pie_entry_animation(start_angle: f64, end_angle: f64) -> &'static str {
    if !start_angle.is_finite() || !end_angle.is_finite() || end_angle >= start_angle {
        "reveal-pie"
    } else {
        "reveal-pie-ccw"
    }
}

#[component]
fn PieChartBody(props: PieChartBodyProps) -> Element {
    let ctx = use_chart();
    let (w, h) = *ctx.canvas_size.read();
    let cx = w * 0.5;
    let cy = h * 0.5;
    let outer_radius = if props.outer_radius.is_finite() && props.outer_radius > 0.0 {
        props.outer_radius
    } else {
        (0.80 * ((w.min(h) - 10.0) * 0.5)).max(16.0)
    };
    let fallback_keys = ctx.series_keys();
    let active_index = props.active_index.or_else(|| ctx.active_index());

    let (primary_key, slices, secondary_computed) = {
        let dataset = ctx.dataset.read();
        let (polar_dataset, value_key) =
            resolve_polar_dataset(&dataset, props.value_key.as_deref(), &fallback_keys);
        let primary = compute_pie_slices(
            &polar_dataset,
            &value_key,
            &PieLayoutParams {
                cx,
                cy,
                inner_radius: props.inner_radius.max(0.0),
                outer_radius,
                start_angle_deg: props.start_angle,
                end_angle_deg: props.end_angle,
                pad_angle_deg: props.pad_angle,
                corner_radius: props.corner_radius,
                sort: props.sort,
                active_index,
                active_outer_radius_offset: props.active_outer_radius_offset,
            },
        );
        let secondary: Vec<(String, Vec<PieSliceGeometry>)> = props
            .secondary_rings
            .iter()
            .map(|ring| {
                let ring_slices = compute_pie_slices(
                    &dataset,
                    &ring.value_key,
                    &PieLayoutParams {
                        cx,
                        cy,
                        inner_radius: ring.inner_radius.max(0.0),
                        outer_radius: ring.outer_radius.max(0.0),
                        start_angle_deg: ring.start_angle,
                        end_angle_deg: ring.end_angle,
                        pad_angle_deg: ring.pad_angle,
                        corner_radius: ring.corner_radius,
                        sort: props.sort,
                        active_index,
                        active_outer_radius_offset: 0.0,
                    },
                );
                (ring.value_key.clone(), ring_slices)
            })
            .collect();
        (value_key, primary, secondary)
    };

    let (hit_spec, kb_targets) = if secondary_computed.is_empty() {
        let targets: Vec<KeyboardHitTarget> = slices
            .iter()
            .map(|s| {
                let (ax, ay) = s.centroid;
                KeyboardHitTarget {
                    datum_index: s.index,
                    series_key: None,
                    label: format!("{}: {}", s.label, format_chart_number(s.value)),
                    x: (ax - 12.0).max(0.0),
                    y: (ay - 12.0).max(0.0),
                    width: 24.0,
                    height: 24.0,
                    anchor_x: ax,
                    anchor_y: ay,
                }
            })
            .collect();
        (PointerHitSpec::PolarPie { cx, cy, slices }, targets)
    } else {
        let mut rings: Vec<(String, Vec<PieSliceGeometry>)> =
            Vec::with_capacity(1 + secondary_computed.len());
        rings.push((primary_key, slices));
        rings.extend(secondary_computed);

        let mut targets = Vec::new();
        for (ring_key, ring_slices) in &rings {
            for s in ring_slices {
                let (ax, ay) = s.centroid;
                targets.push(KeyboardHitTarget {
                    datum_index: s.index,
                    series_key: Some(ring_key.clone()),
                    label: format!("{}: {}", s.label, format_chart_number(s.value)),
                    x: (ax - 12.0).max(0.0),
                    y: (ay - 12.0).max(0.0),
                    width: 24.0,
                    height: 24.0,
                    anchor_x: ax,
                    anchor_y: ay,
                });
            }
        }
        (PointerHitSpec::PolarPieRings { cx, cy, rings }, targets)
    };

    let default_anchors = hit_spec.datum_anchors(&ctx.layout.read());
    let has_above_marks = props.above_marks != VNode::empty();
    let value_key_labels = props.value_key.clone();

    rsx! {
        Svg {
            {props.below_marks}
        }
        Svg {
            marks_overlay: true,
            entry_animation: Some(pie_entry_animation(props.start_angle, props.end_angle)),
            animate: props.animate,
            Pie {
                value_key: props.value_key,
                cx: Some(cx),
                cy: Some(cy),
                inner_radius: props.inner_radius,
                outer_radius: Some(outer_radius),
                active_outer_radius_offset: props.active_outer_radius_offset,
                active_index: props.active_index,
                active_ring_offsets: props.active_ring_offsets,
                stroke_width: props.stroke_width,
                stroke_color: props.stroke_color,
                pad_angle_deg: props.pad_angle,
                corner_radius: props.corner_radius,
                start_angle_deg: props.start_angle,
                end_angle_deg: props.end_angle,
                sort: props.sort,
                show_labels: false,
            }
            for (ring_idx, ring) in props.secondary_rings.iter().enumerate() {
                Pie {
                    key: "pie-secondary-ring-{ring_idx}",
                    value_key: Some(ring.value_key.clone()),
                    cx: Some(cx),
                    cy: Some(cy),
                    inner_radius: ring.inner_radius,
                    outer_radius: Some(ring.outer_radius),
                    active_index: props.active_index,
                    stroke_width: ring.stroke_width,
                    stroke_color: ring.stroke_color.clone(),
                    pad_angle_deg: ring.pad_angle,
                    corner_radius: ring.corner_radius,
                    start_angle_deg: ring.start_angle,
                    end_angle_deg: ring.end_angle,
                    sort: props.sort,
                    show_labels: false,
                }
            }
        }
        if has_above_marks {
            Svg {
                static_overlay: true,
                {props.above_marks}
            }
        }
        if props.show_labels {
            Svg {
                marks_overlay: true,
                entry_animation: Some("reveal-labels-1900"),
                animate: props.animate,
                Pie {
                    value_key: value_key_labels,
                    cx: Some(cx),
                    cy: Some(cy),
                    inner_radius: props.inner_radius,
                    outer_radius: Some(outer_radius),
                    active_outer_radius_offset: props.active_outer_radius_offset,
                    active_index: props.active_index,
                    pad_angle_deg: props.pad_angle,
                    corner_radius: props.corner_radius,
                    start_angle_deg: props.start_angle,
                    end_angle_deg: props.end_angle,
                    sort: props.sort,
                    show_labels: true,
                    label_position: props.label_position,
                    label_source: props.label_source,
                    label_offset: props.label_offset,
                    label_line_length: props.label_line_length,
                    show_label_line: props.show_label_line,
                    label_color: props.label_color,
                    labels_only: true,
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

/// High-level pie and donut chart supporting active slice expansion, slice
/// labels, `above_marks` center labels, and polar pointer/keyboard hit-testing.
#[component]
pub fn PieChart(props: PieChartProps) -> Element {
    let dataset = dataset_from_prop(&props.data);
    let initial_dimension = props.initial_dimension.unwrap_or(DEFAULT_INITIAL_DIMENSION);
    let class = chart_class("cx-pie-chart", props.class.as_deref());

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
            attributes: with_default_slot(props.attributes, "chart-pie"),
            PieChartBody {
                value_key: props.value_key,
                inner_radius: props.inner_radius,
                outer_radius: props.outer_radius,
                pad_angle: props.pad_angle,
                corner_radius: props.corner_radius,
                start_angle: props.start_angle,
                end_angle: props.end_angle,
                sort: props.sort,
                active_outer_radius_offset: props.active_outer_radius_offset,
                active_index: props.active_index,
                active_ring_offsets: props.active_ring_offsets,
                stroke_width: props.stroke_width,
                stroke_color: props.stroke_color,
                show_labels: props.show_labels,
                label_position: props.label_position,
                label_source: props.label_source,
                label_offset: props.label_offset,
                label_line_length: props.label_line_length,
                show_label_line: props.show_label_line,
                label_color: props.label_color,
                secondary_rings: props.secondary_rings,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                animate: props.animate,
                tooltip: props.tooltip,
            }
        }
    }
}
