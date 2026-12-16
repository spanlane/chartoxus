//! High-level [`RadarChart`] composed from `<Chart>`, `<Svg>`, `<RadarGrid>`,
//! `<RadarSeries>`, `<PointerOverlay spec: PointerHitSpec::PolarRadar { ... }>`,
//! `<KeyboardHitLayer>`, and optional `<TooltipAnchor>`.

use chartcore::{
    ChartConfig, ChartDatum, Padding, RadarGridShape, RadarLayoutParams, compute_exact_nice_ticks,
    compute_radar_layout, format_chart_number,
};
use dioxus::prelude::*;

use crate::charts::{chart_class, dataset_from_prop, series_override, with_default_slot};
use crate::context::{DEFAULT_INITIAL_DIMENSION, use_chart};
use crate::primitives::marks::radar::SpokeLabelRenderer;
use crate::primitives::{
    Chart, KeyboardHitLayer, KeyboardHitTarget, PointerHitSpec, PointerOverlay, RadarGrid,
    RadarSeries, Svg, TooltipAnchor,
};

/// Properties for the high-level [`RadarChart`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RadarChartProps {
    /// Optional dataset rows; when empty, adopts the outer [`crate::ChartContext`] dataset.
    #[props(default)]
    pub data: Vec<ChartDatum>,
    /// Optional ordered subset of series keys; defaults to `ctx.series_keys()`.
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
    /// Optional non-negative per-side padding around the radar plot area.
    #[props(default)]
    pub padding: Option<Padding>,
    /// Optional signed `(top, right, bottom, left)` margin in CSS pixels taking
    /// precedence over `padding` without clamping negative values.
    #[props(default)]
    pub margin: Option<(f64, f64, f64, f64)>,
    /// When `true`, forces an isolated [`crate::ChartContext`] instead of adopting an ancestor.
    #[props(default)]
    pub standalone: bool,
    /// Number of concentric radar grid rings (default `4`).
    #[props(default = 4)]
    pub grid_levels: usize,
    /// Grid ring geometry (`Polygon` default, or `Circle`).
    #[props(default)]
    pub grid_shape: RadarGridShape,
    /// Renders concentric grid rings and radial spokes when `true` (default `true`).
    #[props(default = true)]
    pub show_grid: bool,
    /// Optional independent override for concentric grid rings (defaults to `show_grid`).
    #[props(default)]
    pub show_rings: Option<bool>,
    /// Optional independent override for radial spoke lines (defaults to `show_grid`).
    #[props(default)]
    pub show_spokes: Option<bool>,
    /// Optional CSS fill color for the radar grid background ring.
    #[props(default, into)]
    pub grid_fill: Option<String>,
    /// Optional fill opacity for `grid_fill`.
    #[props(default)]
    pub grid_fill_opacity: Option<f64>,
    /// Optional stroke opacity applied to grid rings and spokes.
    #[props(default)]
    pub grid_stroke_opacity: Option<f64>,
    /// Optional group opacity wrapping grid fill, rings, and spokes.
    #[props(default)]
    pub grid_opacity: Option<f64>,
    /// Optional explicit maximum domain value.
    #[props(default)]
    pub max_value: Option<f64>,
    /// When `true`, snaps the inferred domain maximum to a nice value via
    /// [`chartcore::compute_exact_nice_ticks`] (defaults to `true`).
    #[props(default)]
    pub nice_domain: Option<bool>,
    /// Optional explicit absolute CSS pixel radii for concentric grid rings.
    #[props(default)]
    pub custom_radii: Option<Vec<f64>>,
    /// Renders radial value axis ticks when `true`.
    #[props(default)]
    pub show_radius_axis: bool,
    /// Angle in degrees for radius axis ticks.
    #[props(default)]
    pub radius_axis_angle_deg: Option<f64>,
    /// Optional CSS color for radius axis tick labels.
    #[props(default, into)]
    pub radius_axis_color: Option<String>,
    /// Optional custom spoke label renderer `(spoke_index, label, x, y, text_anchor) -> Element`.
    #[props(default)]
    pub spoke_label_renderer: Option<SpokeLabelRenderer>,
    /// Renders axis category labels around the perimeter when `true` (default `true`).
    #[props(default = true)]
    pub show_labels: bool,
    /// Renders dots at every series vertex when `true` (default `false`).
    #[props(default)]
    pub show_dots: bool,
    /// Radius of vertex dots in CSS pixels (default `3.5`).
    #[props(default = 3.5)]
    pub dot_radius: f64,
    /// Polygon fill opacity (default `0.25`).
    #[props(default = 0.25)]
    pub fill_opacity: f64,
    /// Optional per-series polygon fill opacity overrides `(series_key, opacity)`.
    #[props(default)]
    pub series_fill_opacities: Option<Vec<(String, f64)>>,
    /// Polygon stroke width in CSS pixels (default `0.0`, no stroke).
    #[props(default = 0.0)]
    pub stroke_width: f64,
    /// Enables the dual-host CSS entry transition on the marks layer (default `true`).
    #[props(default = true)]
    pub animate: bool,
    /// Custom SVG elements rendered inside `<Svg>` below `<RadarSeries>`.
    #[props(default = VNode::empty())]
    pub below_marks: Element,
    /// Custom SVG elements rendered inside `<Svg>` above `<RadarSeries>`.
    #[props(default = VNode::empty())]
    pub above_marks: Element,
    /// Optional tooltip content rendered inside `<TooltipAnchor>`.
    #[props(default, into)]
    pub tooltip: Option<Element>,
    /// Additional CSS classes appended to `"cx-radar-chart"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML global attributes forwarded to `<Chart>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Props, Clone, PartialEq)]
struct RadarChartBodyProps {
    series: Vec<String>,
    padding: Option<Padding>,
    margin: Option<(f64, f64, f64, f64)>,
    grid_levels: usize,
    grid_shape: RadarGridShape,
    show_grid: bool,
    show_rings: Option<bool>,
    show_spokes: Option<bool>,
    grid_fill: Option<String>,
    grid_fill_opacity: Option<f64>,
    grid_stroke_opacity: Option<f64>,
    grid_opacity: Option<f64>,
    max_value: Option<f64>,
    nice_domain: Option<bool>,
    custom_radii: Option<Vec<f64>>,
    show_radius_axis: bool,
    radius_axis_angle_deg: Option<f64>,
    radius_axis_color: Option<String>,
    spoke_label_renderer: Option<SpokeLabelRenderer>,
    show_labels: bool,
    show_dots: bool,
    dot_radius: f64,
    fill_opacity: f64,
    series_fill_opacities: Option<Vec<(String, f64)>>,
    stroke_width: f64,
    below_marks: Element,
    above_marks: Element,
    animate: bool,
    tooltip: Option<Element>,
}

#[component]
fn RadarChartBody(props: RadarChartBodyProps) -> Element {
    let ctx = use_chart();
    let series_opt = series_override(&props.series);
    let resolved_series = match series_opt {
        Some(ref keys) => keys.clone(),
        None => ctx.series_keys(),
    };

    let (w, h) = *ctx.canvas_size.read();
    let (mt, mr, mb, ml) = if let Some((t, r, b, l)) = props.margin {
        (
            if t.is_finite() { t } else { 0.0 },
            if r.is_finite() { r } else { 0.0 },
            if b.is_finite() { b } else { 0.0 },
            if l.is_finite() { l } else { 0.0 },
        )
    } else if let Some(pad) = props.padding {
        (pad.top, pad.right, pad.bottom, pad.left)
    } else {
        (5.0, 5.0, 5.0, 5.0)
    };
    let inner_w = (w - ml - mr).max(0.0);
    let inner_h = (h - mt - mb).max(0.0);
    let cx = ml + inner_w * 0.5;
    let cy = mt + inner_h * 0.5;
    let max_radius = (0.80 * (inner_w.min(inner_h) * 0.5)).max(20.0);

    let (effective_max, anchors, kb_targets) = {
        let dataset = ctx.dataset.read();
        let config = ctx.config.read();

        let effective_max = if let Some(explicit) =
            props.max_value.filter(|v| v.is_finite() && *v > 0.0)
        {
            Some(explicit)
        } else if props.nice_domain.unwrap_or(true) {
            let mut raw_max = 0.0_f64;
            for row in &dataset.rows {
                for key in &resolved_series {
                    if let Some(val) = row.try_value_for(key)
                        && val.is_finite()
                        && val > raw_max
                    {
                        raw_max = val;
                    }
                }
            }
            if raw_max > 0.0 {
                compute_exact_nice_ticks(0.0, raw_max, 5).last().copied()
            } else {
                None
            }
        } else {
            None
        };

        let layout = compute_radar_layout(
            &dataset,
            &resolved_series,
            &RadarLayoutParams {
                cx,
                cy,
                radius: max_radius,
                levels: props.grid_levels.max(1),
                grid_shape: props.grid_shape,
                max_value: effective_max,
                label_offset: 14.0,
                start_angle_deg: 0.0,
            },
        );

        let mut anchors = Vec::with_capacity(layout.spokes.len());
        let mut targets = Vec::with_capacity(layout.spokes.len());

        for spoke in &layout.spokes {
            let anchor = layout
                .series
                .first()
                .and_then(|s| s.points.get(spoke.index).copied())
                .unwrap_or(spoke.end);
            anchors.push(anchor);

            let label = if let Some(row) = dataset.rows.get(spoke.index) {
                let mut parts = Vec::new();
                for key in &resolved_series {
                    if let Some(val) = row.try_value_for(key) {
                        let name = config.get(key).map(|c| c.label.as_str()).unwrap_or(key);
                        parts.push(format!("{name}: {}", format_chart_number(val)));
                    }
                }
                if parts.is_empty() {
                    spoke.label.clone()
                } else {
                    format!("{}: {}", spoke.label, parts.join(", "))
                }
            } else {
                spoke.label.clone()
            };

            targets.push(KeyboardHitTarget {
                datum_index: spoke.index,
                series_key: None,
                label,
                x: (spoke.end.0 - 12.0).max(0.0),
                y: (spoke.end.1 - 12.0).max(0.0),
                width: 24.0,
                height: 24.0,
                anchor_x: anchor.0,
                anchor_y: anchor.1,
            });
        }

        (effective_max, anchors, targets)
    };

    let hit_spec = PointerHitSpec::PolarRadar {
        cx,
        cy,
        max_radius,
        anchors,
    };

    let default_anchors = hit_spec.datum_anchors(&ctx.layout.read());
    let has_above_marks = props.above_marks != VNode::empty();

    let eff_show_rings = props.show_rings.unwrap_or(props.show_grid);
    let eff_show_spokes = props.show_spokes.unwrap_or(props.show_grid);
    let mount_bg_grid = eff_show_rings || eff_show_spokes || props.show_labels;

    rsx! {
        Svg {
            if mount_bg_grid {
                RadarGrid {
                    levels: props.grid_levels,
                    shape: props.grid_shape,
                    cx: Some(cx),
                    cy: Some(cy),
                    max_radius: Some(max_radius),
                    max_value: effective_max,
                    show_rings: eff_show_rings,
                    show_spokes: eff_show_spokes,
                    show_labels: props.show_labels,
                    grid_fill: props.grid_fill,
                    grid_fill_opacity: props.grid_fill_opacity,
                    grid_stroke_opacity: props.grid_stroke_opacity,
                    grid_opacity: props.grid_opacity,
                    custom_radii: props.custom_radii,
                    show_radius_axis: false,
                    radius_axis_angle_deg: props.radius_axis_angle_deg,
                    spoke_label_renderer: props.spoke_label_renderer,
                }
            }
            {props.below_marks}
        }
        Svg {
            marks_overlay: true,
            entry_animation: Some("reveal-radar"),
            animate: props.animate,
            RadarSeries {
                series_keys: series_opt,
                cx: Some(cx),
                cy: Some(cy),
                max_radius: Some(max_radius),
                max_value: effective_max,
                fill_opacity: props.fill_opacity,
                series_fill_opacities: props.series_fill_opacities,
                stroke_width: props.stroke_width,
                show_dots: props.show_dots,
                dot_radius: props.dot_radius,
            }
        }
        if props.show_radius_axis || has_above_marks {
            Svg {
                static_overlay: true,
                if props.show_radius_axis {
                    RadarGrid {
                        levels: props.grid_levels,
                        shape: props.grid_shape,
                        cx: Some(cx),
                        cy: Some(cy),
                        max_radius: Some(max_radius),
                        max_value: effective_max,
                        show_rings: false,
                        show_spokes: false,
                        show_labels: false,
                        show_radius_axis: true,
                        radius_axis_angle_deg: props.radius_axis_angle_deg,
                        radius_axis_color: props.radius_axis_color,
                        radius_axis_include_zero: true,
                    }
                }
                {props.above_marks}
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

/// High-level radar/spider chart supporting polygon or circular grids,
/// filled/stroked series polygons, vertex dots, and spoke hit-testing.
#[component]
pub fn RadarChart(props: RadarChartProps) -> Element {
    let dataset = dataset_from_prop(&props.data);
    let initial_dimension = props.initial_dimension.unwrap_or(DEFAULT_INITIAL_DIMENSION);
    let class = chart_class("cx-radar-chart", props.class.as_deref());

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
            attributes: with_default_slot(props.attributes, "chart-radar"),
            RadarChartBody {
                series: props.series,
                padding: props.padding,
                margin: props.margin,
                grid_levels: props.grid_levels,
                grid_shape: props.grid_shape,
                show_grid: props.show_grid,
                show_rings: props.show_rings,
                show_spokes: props.show_spokes,
                grid_fill: props.grid_fill,
                grid_fill_opacity: props.grid_fill_opacity,
                grid_stroke_opacity: props.grid_stroke_opacity,
                grid_opacity: props.grid_opacity,
                max_value: props.max_value,
                nice_domain: props.nice_domain,
                custom_radii: props.custom_radii,
                show_radius_axis: props.show_radius_axis,
                radius_axis_angle_deg: props.radius_axis_angle_deg,
                radius_axis_color: props.radius_axis_color,
                spoke_label_renderer: props.spoke_label_renderer,
                show_labels: props.show_labels,
                show_dots: props.show_dots,
                dot_radius: props.dot_radius,
                fill_opacity: props.fill_opacity,
                series_fill_opacities: props.series_fill_opacities,
                stroke_width: props.stroke_width,
                below_marks: props.below_marks,
                above_marks: props.above_marks,
                animate: props.animate,
                tooltip: props.tooltip,
            }
        }
    }
}
