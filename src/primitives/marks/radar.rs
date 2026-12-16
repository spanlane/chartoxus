//! `<RadarGrid>` and `<RadarSeries>` SVG mark primitives powered by
//! [`chartcore::compute_radar_layout`].

use chartcore::{
    RadarGridShape, RadarLayoutParams, RadarRadiusTick, compute_radar_layout,
    compute_radar_layout_with_radii, compute_radar_radius_ticks, format_chart_number,
    sanitize_css_value,
};
use dioxus::prelude::*;

use crate::context::use_chart;
use crate::primitives::marks::{
    DEFAULT_DIMMED_OPACITY, merge_class, resolve_mark_color, resolve_mark_series_keys,
    resolve_series_opacity,
};

/// Computes the default outer radius for radar charts given canvas `(w, h)`.
#[must_use]
fn default_radar_radius(w: f64, h: f64) -> f64 {
    (w.min(h) * 0.5 - 32.0).max(20.0)
}

/// Custom radar spoke label renderer `(spoke_index, label, x, y, text_anchor) -> Element`.
pub type SpokeLabelRenderer = Callback<(usize, String, f64, f64, String), Element>;

/// Properties for the [`RadarGrid`] SVG primitive.
#[derive(Props, Clone, PartialEq)]
pub struct RadarGridProps {
    /// Number of concentric grid rings (default `5`).
    #[props(default = 5)]
    pub levels: usize,
    /// Grid ring geometry (`Polygon` or `Circle`, default `Polygon`).
    #[props(default)]
    pub shape: RadarGridShape,
    /// Center X coordinate in CSS pixels; defaults to `canvas_width * 0.5`.
    #[props(default)]
    pub cx: Option<f64>,
    /// Center Y coordinate in CSS pixels; defaults to `canvas_height * 0.5`.
    #[props(default)]
    pub cy: Option<f64>,
    /// Outer radius of the radar grid; defaults to `(min(w, h) * 0.5 - 32.0).max(20.0)`.
    #[props(default)]
    pub max_radius: Option<f64>,
    /// Optional explicit maximum domain value.
    #[props(default)]
    pub max_value: Option<f64>,
    /// Radial offset beyond `max_radius` for spoke labels (default `14.0`).
    #[props(default = 14.0)]
    pub label_offset: f64,
    /// Angle in degrees for axis 0 (`0.0` = 12 o'clock, clockwise).
    #[props(default = 0.0)]
    pub start_angle_deg: f64,
    /// Renders concentric grid rings when `true` (default `true`).
    #[props(default = true)]
    pub show_rings: bool,
    /// Renders radial spoke lines from center to perimeter when `true` (default `true`).
    #[props(default = true)]
    pub show_spokes: bool,
    /// Renders axis category labels around the perimeter when `true` (default `true`).
    #[props(default = true)]
    pub show_labels: bool,
    /// Optional CSS fill color for the radar grid background ring.
    #[props(default, into)]
    pub grid_fill: Option<String>,
    /// Optional fill opacity for `grid_fill` (defaults to `0.15`).
    #[props(default)]
    pub grid_fill_opacity: Option<f64>,
    /// Optional stroke opacity applied to grid rings and spokes.
    #[props(default)]
    pub grid_stroke_opacity: Option<f64>,
    /// Optional group opacity wrapping grid fill, rings, and spokes (excluding
    /// perimeter labels and radius axis ticks).
    #[props(default)]
    pub grid_opacity: Option<f64>,
    /// Optional explicit absolute CSS pixel radii for concentric grid rings.
    #[props(default)]
    pub custom_radii: Option<Vec<f64>>,
    /// Renders radial value axis ticks along `radius_axis_angle_deg` when `true`.
    #[props(default)]
    pub show_radius_axis: bool,
    /// Angle in degrees for radius axis ticks (`0.0` = 12 o'clock, defaults to `30.0`).
    #[props(default)]
    pub radius_axis_angle_deg: Option<f64>,
    /// Optional CSS color for radius axis tick labels (defaults to `"var(--muted-foreground, #6b7280)"`).
    #[props(default, into)]
    pub radius_axis_color: Option<String>,
    /// Includes the `0` center tick when `show_radius_axis == true` (default `true`).
    #[props(default = true)]
    pub radius_axis_include_zero: bool,
    /// Optional custom spoke label renderer `(spoke_index, label, x, y, text_anchor) -> Element`.
    #[props(default)]
    pub spoke_label_renderer: Option<SpokeLabelRenderer>,
    /// Additional CSS classes appended to `"cx-radar-grid"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Concentric radar grid rings (`Polygon` or `Circle`), spokes, and perimeter labels.
#[component]
pub fn RadarGrid(props: RadarGridProps) -> Element {
    let ctx = use_chart();
    let dataset = ctx.dataset.read();
    if dataset.is_empty() {
        return rsx! {};
    }

    let (w, h) = *ctx.canvas_size.read();
    let cx = props.cx.filter(|v| v.is_finite()).unwrap_or(w * 0.5);
    let cy = props.cy.filter(|v| v.is_finite()).unwrap_or(h * 0.5);
    let radius = props
        .max_radius
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or_else(|| default_radar_radius(w, h));

    let series_keys = ctx.series_keys();
    let params = RadarLayoutParams {
        cx,
        cy,
        radius,
        levels: props.levels.max(1),
        grid_shape: props.shape,
        max_value: props.max_value,
        label_offset: props.label_offset,
        start_angle_deg: props.start_angle_deg,
    };

    let layout = compute_radar_layout_with_radii(
        &dataset,
        &series_keys,
        &params,
        props.custom_radii.as_deref(),
    );
    let group_class = merge_class("cx-radar-grid", props.class.as_deref());
    let shape_attr = match props.shape {
        RadarGridShape::Polygon => "polygon",
        RadarGridShape::Circle => "circle",
    };
    let grid_fill_color = props.grid_fill.as_deref().and_then(sanitize_css_value);
    let grid_fill_opacity = props
        .grid_fill_opacity
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 1.0))
        .unwrap_or(0.15);
    let grid_stroke_opacity = props
        .grid_stroke_opacity
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 1.0));
    let grid_opacity = props
        .grid_opacity
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 1.0));
    let effective_fill_opacity = grid_fill_opacity * grid_opacity.unwrap_or(1.0);
    let effective_stroke_opacity = match (grid_stroke_opacity, grid_opacity) {
        (Some(s), Some(g)) => Some(s * g),
        (Some(s), None) => Some(s),
        (None, Some(g)) => Some(g),
        (None, None) => None,
    };
    let radius_axis_color = props
        .radius_axis_color
        .as_deref()
        .and_then(sanitize_css_value)
        .unwrap_or_else(|| "var(--muted-foreground, #6b7280)".to_owned());
    let radius_axis_style = format!("color: {radius_axis_color};");
    let radius_ticks = if props.show_radius_axis {
        let mut ticks = compute_radar_radius_ticks(
            layout.cx,
            layout.cy,
            layout.radius,
            layout.max_value,
            props.levels.max(1),
            props.radius_axis_angle_deg.unwrap_or(30.0),
        );
        if props.radius_axis_include_zero && !ticks.is_empty() {
            ticks.insert(
                0,
                RadarRadiusTick {
                    value: 0.0,
                    radius: 0.0,
                    x: layout.cx,
                    y: layout.cy,
                },
            );
        }
        ticks
    } else {
        Vec::new()
    };

    let render_grid_geometry = props.show_rings || props.show_spokes;

    rsx! {
        g {
            "data-chart-radar-grid": "",
            "data-grid-shape": "{shape_attr}",
            class: "{group_class}",
            if render_grid_geometry {
                if props.show_rings {
                    if let Some(ref fill_color) = grid_fill_color {
                        for ring in layout.grid_rings.iter() {
                            path {
                                key: "ring-fill-{ring.level}",
                                "data-chart-radar-grid-fill": "",
                                "data-level": "{ring.level}",
                                class: "cx-radar-grid-fill",
                                d: "{ring.path}",
                                style: "color: {fill_color};",
                                fill: "currentColor",
                                fill_opacity: "{effective_fill_opacity}",
                                stroke: "none",
                            }
                        }
                    }
                    for ring in layout.grid_rings.iter() {
                        path {
                            key: "ring-{ring.level}",
                            "data-chart-radar-ring": "",
                            "data-level": "{ring.level}",
                            class: "cx-radar-ring",
                            d: "{ring.path}",
                            fill: "none",
                            style: "color: var(--border, #d1d5db);",
                            stroke: "currentColor",
                            stroke_width: "1",
                            stroke_opacity: effective_stroke_opacity.map(|o| format!("{o}")),
                        }
                    }
                }
                if props.show_spokes {
                    for spoke in layout.spokes.iter() {
                        line {
                            key: "spoke-{spoke.index}",
                            "data-chart-radar-spoke": "",
                            "data-index": "{spoke.index}",
                            class: "cx-radar-spoke",
                            x1: "{layout.cx:.2}",
                            y1: "{layout.cy:.2}",
                            x2: "{spoke.end.0:.2}",
                            y2: "{spoke.end.1:.2}",
                            style: "color: var(--border, #d1d5db);",
                            stroke: "currentColor",
                            stroke_width: "1",
                            stroke_opacity: effective_stroke_opacity.map(|o| format!("{o}")),
                        }
                    }
                }
            }
            if props.show_radius_axis {
                for (tick_idx, tick) in radius_ticks.iter().enumerate() {
                    text {
                        key: "radar-radius-tick-{tick_idx}",
                        "data-chart-radar-radius-tick": "",
                        "data-index": "{tick_idx}",
                        class: "cx-radar-radius-tick",
                        x: "{tick.x:.2}",
                        y: "{tick.y:.2}",
                        text_anchor: "middle",
                        dominant_baseline: "central",
                        font_size: "10",
                        style: "{radius_axis_style}",
                        fill: "currentColor",
                        "{format_chart_number(tick.value)}"
                    }
                }
            }
            if props.show_labels {
                for spoke in layout.spokes.iter() {
                    {
                        let (lx, ly) = spoke.label_pos;
                        let dx = lx - layout.cx;
                        let anchor = if dx.abs() < 4.0 {
                            "middle"
                        } else if dx > 0.0 {
                            "start"
                        } else {
                            "end"
                        };
                        if let Some(renderer) = props.spoke_label_renderer {
                            let custom_el = renderer.call((
                                spoke.index,
                                spoke.label.clone(),
                                lx,
                                ly,
                                anchor.to_owned(),
                            ));
                            rsx! {
                                g {
                                    key: "radar-label-{spoke.index}",
                                    {custom_el}
                                }
                            }
                        } else {
                            rsx! {
                                text {
                                    key: "radar-label-{spoke.index}",
                                    "data-chart-radar-label": "",
                                    "data-index": "{spoke.index}",
                                    class: "cx-radar-label",
                                    x: "{lx:.2}",
                                    y: "{ly:.2}",
                                    text_anchor: "{anchor}",
                                    dominant_baseline: "central",
                                    font_size: "12",
                                    style: "color: var(--muted-foreground, #6b7280);",
                                    fill: "currentColor",
                                    "{spoke.label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Properties for the [`RadarSeries`] SVG primitive.
#[derive(Props, Clone, PartialEq)]
pub struct RadarSeriesProps {
    /// Optional explicit subset/order of series keys; defaults to `ctx.series_keys()`.
    #[props(default)]
    pub series_keys: Option<Vec<String>>,
    /// Center X coordinate in CSS pixels; defaults to `canvas_width * 0.5`.
    #[props(default)]
    pub cx: Option<f64>,
    /// Center Y coordinate in CSS pixels; defaults to `canvas_height * 0.5`.
    #[props(default)]
    pub cy: Option<f64>,
    /// Outer radius of the radar chart; defaults to `(min(w, h) * 0.5 - 32.0).max(20.0)`.
    #[props(default)]
    pub max_radius: Option<f64>,
    /// Optional explicit maximum domain value.
    #[props(default)]
    pub max_value: Option<f64>,
    /// Angle in degrees for axis 0 (`0.0` = 12 o'clock, clockwise).
    #[props(default = 0.0)]
    pub start_angle_deg: f64,
    /// Polygon fill opacity (default `0.35`).
    #[props(default = 0.35)]
    pub fill_opacity: f64,
    /// Optional per-series polygon fill opacity overrides `(series_key, opacity)`.
    #[props(default)]
    pub series_fill_opacities: Option<Vec<(String, f64)>>,
    /// Polygon stroke width in CSS pixels (default `0.0`, no stroke).
    #[props(default = 0.0)]
    pub stroke_width: f64,
    /// Renders dots at every series vertex when `true` (default `false`).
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
    /// Opacity applied to non-active series when another series is focused (default `0.25`).
    #[props(default = DEFAULT_DIMMED_OPACITY)]
    pub dimmed_opacity: f64,
    /// Additional CSS classes appended to `"cx-radar-series"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Closed radar series polygons and optional vertex dots.
#[component]
pub fn RadarSeries(props: RadarSeriesProps) -> Element {
    let ctx = use_chart();
    let dataset = ctx.dataset.read();
    let series_keys = resolve_mark_series_keys(&ctx, props.series_keys.as_deref());
    if dataset.is_empty() || series_keys.is_empty() {
        return rsx! {};
    }

    let (w, h) = *ctx.canvas_size.read();
    let cx = props.cx.filter(|v| v.is_finite()).unwrap_or(w * 0.5);
    let cy = props.cy.filter(|v| v.is_finite()).unwrap_or(h * 0.5);
    let radius = props
        .max_radius
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or_else(|| default_radar_radius(w, h));

    let params = RadarLayoutParams {
        cx,
        cy,
        radius,
        levels: 1,
        grid_shape: RadarGridShape::Polygon,
        max_value: props.max_value,
        label_offset: 0.0,
        start_angle_deg: props.start_angle_deg,
    };

    let layout = compute_radar_layout(&dataset, &series_keys, &params);
    let active_series = ctx.active_series();
    let active_index = ctx.active_index();

    let fill_opacity = if props.fill_opacity.is_finite() {
        props.fill_opacity.clamp(0.0, 1.0)
    } else {
        0.35
    };
    let stroke_width = if props.stroke_width.is_finite() && props.stroke_width >= 0.0 {
        props.stroke_width
    } else {
        0.0
    };
    let dot_r = if props.dot_radius.is_finite() && props.dot_radius > 0.0 {
        props.dot_radius
    } else {
        3.5
    };
    let halo_outer_r = dot_r + 4.0;
    let halo_inner_r = dot_r + 1.0;

    let group_class = merge_class("cx-radar-series", props.class.as_deref());

    rsx! {
        g {
            "data-chart-radar-series": "",
            class: "{group_class}",
            for (series_idx, series) in layout.series.iter().enumerate() {
                {
                    let color = resolve_mark_color(&series.key, series_idx, None);
                    let style = format!("color: {color};");
                    let opacity = resolve_series_opacity(
                        active_series.as_deref(),
                        &series.key,
                        props.dimmed_opacity,
                    );
                    let dom_key = format!("radar-series-{series_idx}-{}", series.key);
                    let series_fill_opacity = props
                        .series_fill_opacities
                        .as_deref()
                        .and_then(|list| {
                            list.iter()
                                .find(|(k, _)| k == &series.key)
                                .map(|(_, o)| *o)
                        })
                        .filter(|o| o.is_finite())
                        .map(|o| o.clamp(0.0, 1.0))
                        .unwrap_or(fill_opacity);

                    rsx! {
                        g {
                            key: "{dom_key}",
                            "data-chart-radar-polygon-group": "",
                            "data-series": "{series.key}",
                            class: "cx-radar-polygon-group",
                            style: "{style}",
                            opacity: "{opacity}",
                            if !series.path.is_empty() {
                                path {
                                    "data-chart-radar-polygon": "",
                                    "data-series": "{series.key}",
                                    class: "cx-radar-polygon",
                                    d: "{series.path}",
                                    fill: "currentColor",
                                    fill_opacity: "{series_fill_opacity}",
                                    stroke: if stroke_width > 0.0 { "currentColor" } else { "none" },
                                    stroke_width: if stroke_width > 0.0 { "{stroke_width}" },
                                    stroke_linejoin: "round",
                                }
                            }
                            if props.show_dots {
                                for (pt_idx, &(px, py)) in series.points.iter().enumerate() {
                                    circle {
                                        key: "radar-dot-{series_idx}-{pt_idx}",
                                        "data-chart-radar-dot": "",
                                        "data-series": "{series.key}",
                                        "data-index": "{pt_idx}",
                                        class: "cx-radar-dot",
                                        cx: "{px:.2}",
                                        cy: "{py:.2}",
                                        r: "{dot_r:.2}",
                                        fill: "currentColor",
                                    }
                                }
                            }
                            if props.show_active_dot || props.show_active_halo {
                                if let Some(act_idx) = active_index {
                                    if let Some(&(ax, ay)) = series.points.get(act_idx) {
                                        if props.show_active_halo {
                                            g {
                                                "data-chart-active-halo": "",
                                                "data-series": "{series.key}",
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
                                                "data-series": "{series.key}",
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
