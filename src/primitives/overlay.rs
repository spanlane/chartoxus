//! Interactive chart overlays: SVG [`Highlight`], childless HTML
//! [`PointerOverlay`], accessible [`KeyboardHitLayer`], and single pixel-mode
//! [`TooltipAnchor`].

use chartcore::{
    ActiveAnchor, BarOrientation, CartesianLayout, InteractionAction, PieSliceGeometry,
    RadialBarGeometry, compute_tooltip_translation, resolve_cartesian_hover_index, resolve_pie_hit,
    resolve_radar_spoke_hit, resolve_radial_ring_hit,
};
use dioxus::prelude::*;

use crate::context::use_chart;

// ---------------------------------------------------------------------------
// Highlight
// ---------------------------------------------------------------------------

/// Properties for [`Highlight`].
#[derive(Props, Clone, PartialEq)]
pub struct HighlightProps {
    /// Draws a cursor line through the active datum (default `true`).
    #[props(default = true)]
    pub show_line: bool,
    /// Draws a shaded category band around the active datum (default `false`).
    #[props(default)]
    pub show_band: bool,
    /// Additional CSS classes appended to `"cx-highlight"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// SVG hover/pinned cursor line and/or band highlight.
///
/// Continues rendering when an active or pinned datum exists even if tooltip
/// output is suppressed (`interaction.suppressed == true`).
#[component]
pub fn Highlight(props: HighlightProps) -> Element {
    let ctx = use_chart();
    let interaction = ctx.interaction.read().clone();
    let Some(active_idx) = interaction.hovered_index.or(interaction.pinned_index) else {
        return rsx! {};
    };

    let layout = *ctx.layout.read();
    let orientation = *ctx.orientation.read();
    let band_scale = ctx.category_band_scale(0.2, 0.1);
    let anchor = interaction.anchor.or(interaction.pinned_anchor);

    let plot_x = layout.plot_x;
    let plot_y = layout.plot_y;
    let plot_w = layout.plot_width;
    let plot_h = layout.plot_height;

    let hl_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-highlight {extra}"),
        _ => "cx-highlight".to_owned(),
    };

    match orientation {
        BarOrientation::Vertical => {
            let center_x = band_scale
                .center_index(active_idx)
                .or_else(|| anchor.map(|a| a.x))
                .unwrap_or(plot_x + plot_w * 0.5);
            let raw_slot_w = if band_scale.step() > 0.0 {
                band_scale.step()
            } else {
                band_scale.bandwidth()
            }
            .max(2.0);
            let plot_right = plot_x + plot_w;
            let band_x = (center_x - raw_slot_w * 0.5).clamp(plot_x, plot_right);
            let band_end = (center_x + raw_slot_w * 0.5).clamp(plot_x, plot_right);
            let band_w = (band_end - band_x).max(0.0);

            rsx! {
                g {
                    "data-chart-highlight": "",
                    "data-index": "{active_idx}",
                    class: "{hl_class}",
                    if props.show_band {
                        rect {
                            "data-chart-highlight-band": "",
                            x: "{band_x:.2}",
                            y: "{plot_y:.2}",
                            width: "{band_w:.2}",
                            height: "{plot_h:.2}",
                            fill: "var(--muted, #f4f4f5)",
                        }
                    }
                    if props.show_line {
                        line {
                            "data-chart-highlight-line": "",
                            x1: "{center_x:.2}",
                            y1: "{plot_y:.2}",
                            x2: "{center_x:.2}",
                            y2: "{plot_y + plot_h:.2}",
                            stroke: "var(--border, #e4e4e7)",
                            stroke_width: "1",
                        }
                    }
                }
            }
        }
        BarOrientation::Horizontal => {
            let center_y = band_scale
                .center_index(active_idx)
                .or_else(|| anchor.map(|a| a.y))
                .unwrap_or(plot_y + plot_h * 0.5);
            let raw_slot_h = if band_scale.step() > 0.0 {
                band_scale.step()
            } else {
                band_scale.bandwidth()
            }
            .max(2.0);
            let plot_bottom = plot_y + plot_h;
            let band_y = (center_y - raw_slot_h * 0.5).clamp(plot_y, plot_bottom);
            let band_end = (center_y + raw_slot_h * 0.5).clamp(plot_y, plot_bottom);
            let band_h = (band_end - band_y).max(0.0);

            rsx! {
                g {
                    "data-chart-highlight": "",
                    "data-index": "{active_idx}",
                    class: "{hl_class}",
                    if props.show_band {
                        rect {
                            "data-chart-highlight-band": "",
                            x: "{plot_x:.2}",
                            y: "{band_y:.2}",
                            width: "{plot_w:.2}",
                            height: "{band_h:.2}",
                            fill: "var(--muted, #f4f4f5)",
                        }
                    }
                    if props.show_line {
                        line {
                            "data-chart-highlight-line": "",
                            x1: "{plot_x:.2}",
                            y1: "{center_y:.2}",
                            x2: "{plot_x + plot_w:.2}",
                            y2: "{center_y:.2}",
                            stroke: "var(--border, #e4e4e7)",
                            stroke_width: "1",
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// PointerOverlay
// ---------------------------------------------------------------------------

/// Hit-testing geometry specification for [`PointerOverlay`].
#[derive(Clone, Debug, PartialEq)]
pub enum PointerHitSpec {
    /// Vertical cartesian chart with category X centers and tooltip anchors.
    CartesianBand {
        /// Horizontal X pixel center for each datum.
        centers: Vec<f64>,
        /// Tooltip `(x, y)` pixel anchor for each datum.
        anchors: Vec<(f64, f64)>,
    },
    /// Horizontal cartesian chart with category Y centers and tooltip anchors.
    HorizontalBand {
        /// Vertical Y pixel center for each datum.
        centers: Vec<f64>,
        /// Tooltip `(x, y)` pixel anchor for each datum.
        anchors: Vec<(f64, f64)>,
    },
    /// Pie / donut polar sectors.
    PolarPie {
        /// Polar center X in CSS pixels.
        cx: f64,
        /// Polar center Y in CSS pixels.
        cy: f64,
        /// Slice geometries produced by `chartcore::compute_pie_slices`.
        slices: Vec<PieSliceGeometry>,
    },
    /// Radar spokes around `(cx, cy)`.
    PolarRadar {
        /// Polar center X in CSS pixels.
        cx: f64,
        /// Polar center Y in CSS pixels.
        cy: f64,
        /// Maximum hit radius in CSS pixels.
        max_radius: f64,
        /// Tooltip `(x, y)` pixel anchor for each spoke.
        anchors: Vec<(f64, f64)>,
    },
    /// Concentric radial bars or partial gauges around `(cx, cy)`.
    PolarRadial {
        /// Polar center X in CSS pixels.
        cx: f64,
        /// Polar center Y in CSS pixels.
        cy: f64,
        /// Bar geometries produced by `chartcore::compute_radial_bars`.
        bars: Vec<RadialBarGeometry>,
        /// When `true`, hit-tests the full background track sweep rather than
        /// only the filled arc sweep.
        hit_track: bool,
    },
}

impl PointerHitSpec {
    /// Resolves CSS pixel coordinates `(px, py)` relative to the chart canvas
    /// into `(datum_index, ActiveAnchor)`.
    #[must_use]
    pub fn resolve(&self, px: f64, py: f64, layout: &CartesianLayout) -> Option<(usize, ActiveAnchor)> {
        match self {
            Self::CartesianBand { centers, anchors } => {
                if !py.is_finite() || py < layout.plot_y || py > layout.plot_y + layout.plot_height {
                    return None;
                }
                let idx = resolve_cartesian_hover_index(px, centers, layout.plot_x, layout.plot_width)?;
                let ax = centers
                    .get(idx)
                    .copied()
                    .or_else(|| anchors.get(idx).map(|a| a.0))
                    .unwrap_or(px);
                let min_y = layout.plot_y;
                let max_y = (layout.plot_y + layout.plot_height).max(min_y);
                let ay = py.clamp(min_y, max_y);
                Some((idx, ActiveAnchor::new(ax, ay)))
            }
            Self::HorizontalBand { centers, anchors } => {
                if !px.is_finite() || px < layout.plot_x || px > layout.plot_x + layout.plot_width {
                    return None;
                }
                let idx = resolve_cartesian_hover_index(py, centers, layout.plot_y, layout.plot_height)?;
                let min_x = layout.plot_x;
                let max_x = (layout.plot_x + layout.plot_width).max(min_x);
                let ax = px.clamp(min_x, max_x);
                let ay = centers
                    .get(idx)
                    .copied()
                    .or_else(|| anchors.get(idx).map(|a| a.1))
                    .unwrap_or(py);
                Some((idx, ActiveAnchor::new(ax, ay)))
            }
            Self::PolarPie { cx, cy, slices } => {
                let idx = resolve_pie_hit(px, py, *cx, *cy, slices)?;
                let (ax, ay) = if px.is_finite() && py.is_finite() {
                    (px, py)
                } else {
                    slices
                        .iter()
                        .find(|s| s.index == idx)
                        .map(|s| s.centroid)
                        .unwrap_or((*cx, *cy))
                };
                Some((idx, ActiveAnchor::new(ax, ay)))
            }
            Self::PolarRadar {
                cx,
                cy,
                max_radius,
                anchors,
            } => {
                let idx = resolve_radar_spoke_hit(px, py, *cx, *cy, *max_radius, anchors.len())?;
                let (ax, ay) = if px.is_finite() && py.is_finite() {
                    (px, py)
                } else {
                    anchors.get(idx).copied().unwrap_or((*cx, *cy))
                };
                Some((idx, ActiveAnchor::new(ax, ay)))
            }
            Self::PolarRadial {
                cx,
                cy,
                bars,
                hit_track,
            } => {
                let idx = resolve_radial_ring_hit(px, py, *cx, *cy, bars, *hit_track)?;
                let (ax, ay) = if px.is_finite() && py.is_finite() {
                    (px, py)
                } else {
                    bars.iter()
                        .find(|b| b.row_index == idx)
                        .map(|b| b.centroid)
                        .unwrap_or((*cx, *cy))
                };
                Some((idx, ActiveAnchor::new(ax, ay)))
            }
        }
    }
}

/// Properties for [`PointerOverlay`].
#[derive(Props, Clone, PartialEq)]
pub struct PointerOverlayProps {
    /// Geometry specification used to resolve pointer coordinates to datums.
    pub spec: PointerHitSpec,
    /// Additional CSS classes appended to `"cx-pointer-layer"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Strictly childless HTML pointer capture layer positioned 1:1 over `<Svg>`.
///
/// Reads `evt.element_coordinates()` so hit-testing works identically on Web
/// and Blitz Native (where inline `<svg>` is rasterized as an atomic replaced
/// image).
#[component]
pub fn PointerOverlay(props: PointerOverlayProps) -> Element {
    let mut ctx = use_chart();
    let layer_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-pointer-layer {extra}"),
        _ => "cx-pointer-layer".to_owned(),
    };

    let spec_move = props.spec.clone();
    let spec_click = props.spec.clone();

    rsx! {
        div {
            "data-chart-pointer-layer": "",
            "data-slot": "chart-pointer-layer",
            class: "{layer_class}",
            style: "position: absolute; inset: 0; background: transparent;",
            onmousemove: move |evt: MouseEvent| {
                let coords = evt.element_coordinates();
                let layout = *ctx.layout.peek();
                match spec_move.resolve(coords.x, coords.y, &layout) {
                    Some((index, anchor)) => {
                        ctx.dispatch(InteractionAction::PointerHover {
                            index,
                            series: None,
                            anchor: Some(anchor),
                        });
                    }
                    None => {
                        ctx.dispatch(InteractionAction::PointerLeave);
                    }
                }
            },
            onmouseleave: move |_| {
                ctx.dispatch(InteractionAction::PointerLeave);
            },
            onclick: move |evt: MouseEvent| {
                let coords = evt.element_coordinates();
                let layout = *ctx.layout.peek();
                if let Some((index, anchor)) = spec_click.resolve(coords.x, coords.y, &layout) {
                    ctx.dispatch(InteractionAction::DatumClick {
                        index,
                        series: None,
                        anchor: Some(anchor),
                    });
                }
            },
        }
    }
}

// ---------------------------------------------------------------------------
// KeyboardHitLayer
// ---------------------------------------------------------------------------

/// Pixel-positioned keyboard focus target representing a single interactive
/// datum, slice, spoke, or ring.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardHitTarget {
    /// Dataset row index.
    pub datum_index: usize,
    /// Optional series key associated with this target.
    pub series_key: Option<String>,
    /// Accessible `aria-label` announced to screen readers.
    pub label: String,
    /// Left position in CSS pixels.
    pub x: f64,
    /// Top position in CSS pixels.
    pub y: f64,
    /// Width in CSS pixels.
    pub width: f64,
    /// Height in CSS pixels.
    pub height: f64,
    /// Tooltip anchor X in CSS pixels.
    pub anchor_x: f64,
    /// Tooltip anchor Y in CSS pixels.
    pub anchor_y: f64,
}

/// Properties for [`KeyboardHitLayer`].
#[derive(Props, Clone, PartialEq)]
pub struct KeyboardHitLayerProps {
    /// Interactive focusable datum targets.
    pub targets: Vec<KeyboardHitTarget>,
}

/// Renders `pointer-events: none` pixel-positioned `<button type="button">`
/// elements so `Tab`/`Shift+Tab`, `Enter`/`Space` (pin toggle), and `Escape`
/// work identically on Web and Blitz Native without intercepting pointer
/// coordinates from [`PointerOverlay`].
#[component]
pub fn KeyboardHitLayer(props: KeyboardHitLayerProps) -> Element {
    let ctx = use_chart();

    rsx! {
        for target in props.targets {
            {
                let mut ctx_focus = ctx;
                let mut ctx_blur = ctx;
                let mut ctx_click = ctx;
                let mut ctx_key = ctx;

                let idx = target.datum_index;
                let series_focus = target.series_key.clone();
                let series_click = target.series_key.clone();
                let series_key = target.series_key.clone();
                let anchor = ActiveAnchor::new(target.anchor_x, target.anchor_y);
                let width = target.width.max(1.0);
                let height = target.height.max(1.0);
                let btn_style = format!(
                    "position: absolute; left: {:.2}px; top: {:.2}px; width: {width:.2}px; height: {height:.2}px; pointer-events: none; background: transparent; border: 0; padding: 0;",
                    target.x, target.y,
                );

                rsx! {
                    button {
                        key: "cx-hit-{idx}",
                        r#type: "button",
                        "data-chart-hit-target": "",
                        "data-slot": "chart-hit-target",
                        "data-index": "{idx}",
                        "aria-label": "{target.label}",
                        class: "cx-hit-target",
                        style: "{btn_style}",
                        onfocus: move |_| {
                            ctx_focus.dispatch(InteractionAction::KeyboardFocus {
                                index: idx,
                                series: series_focus.clone(),
                                anchor: Some(anchor),
                            });
                        },
                        onblur: move |_| {
                            ctx_blur.dispatch(InteractionAction::KeyboardBlur);
                        },
                        onclick: move |_| {
                            ctx_click.dispatch(InteractionAction::KeyboardActivate {
                                index: idx,
                                series: series_click.clone(),
                                anchor: Some(anchor),
                            });
                        },
                        onkeydown: move |evt: KeyboardEvent| {
                            match evt.key() {
                                Key::Named(NamedKey::Enter) => {
                                    evt.prevent_default();
                                    ctx_key.dispatch(InteractionAction::KeyboardActivate {
                                        index: idx,
                                        series: series_key.clone(),
                                        anchor: Some(anchor),
                                    });
                                }
                                Key::Character(ref ch) if ch == " " => {
                                    evt.prevent_default();
                                    ctx_key.dispatch(InteractionAction::KeyboardActivate {
                                        index: idx,
                                        series: series_key.clone(),
                                        anchor: Some(anchor),
                                    });
                                }
                                Key::Named(NamedKey::Escape) => {
                                    ctx_key.dispatch(InteractionAction::Escape);
                                }
                                _ => {}
                            }
                        },
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// TooltipAnchor
// ---------------------------------------------------------------------------

/// Properties for [`TooltipAnchor`].
#[derive(Props, Clone, PartialEq)]
pub struct TooltipAnchorProps {
    /// Expected or fallback `(width, height)` of the tooltip card in CSS pixels
    /// used for edge flip/clamp math (default `(150.0, 84.0)`).
    #[props(default = (150.0, 84.0))]
    pub tooltip_size: (f64, f64),
    /// Pixel spacing between the active anchor and the tooltip box (default `12.0`).
    #[props(default = 12.0)]
    pub gap: f64,
    /// CSS transform transition duration in milliseconds when the tooltip moves
    /// between anchors (default `400`; `0` disables CSS transition).
    #[props(default = 400)]
    pub transition_duration_ms: u32,
    /// When `true` (default), applies the transform transition on initial entry
    /// from the persistent `(0px, 0px)` hidden origin (Recharts-style entry).
    /// When `false`, suppresses the transition on Frame 1 until the anchor moves.
    #[props(default = true)]
    pub animate_on_enter: bool,
    /// Additional CSS classes appended to `"cx-tooltip-anchor"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Optional extra HTML global attributes forwarded to the anchor `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tooltip content rendered inside the positioned wrapper.
    #[props(default)]
    pub children: Element,
}

/// Single pixel-mode floating tooltip anchor positioned via
/// [`compute_tooltip_translation`] + [`ChartContext::plot_offset`](crate::context::ChartContext::plot_offset).
///
/// Renders its outer `<div data-chart-tooltip-anchor>` wrapper persistently so
/// CSS `transform` transitions can animate smoothly from `(0px, 0px)` on entry
/// when `animate_on_enter` is `true`, hiding with `visibility: hidden` and
/// empty children whenever there is no active datum/series or when
/// `interaction.suppressed` is `true`.
#[component]
pub fn TooltipAnchor(props: TooltipAnchorProps) -> Element {
    let mut measured_size = use_signal(|| Option::<(f64, f64)>::None);
    let mut initial_anchor = use_hook(|| CopyValue::new(Option::<ActiveAnchor>::None));
    let mut has_moved = use_hook(|| CopyValue::new(false));
    let ctx = use_chart();
    let interaction = ctx.interaction.read().clone();
    let is_active = !interaction.suppressed && ctx.has_active();

    let anchor_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-tooltip-anchor {extra}"),
        _ => "cx-tooltip-anchor".to_owned(),
    };

    let anchor_style = if !is_active {
        initial_anchor.set(None);
        has_moved.set(false);
        "position: absolute; left: 0; top: 0; transform: translate(0px, 0px); visibility: hidden; transition: none; pointer-events: none; z-index: 50;".to_owned()
    } else {
        let layout = *ctx.layout.read();
        let (ox, oy) = *ctx.plot_offset.read();
        let ox = if ox.is_finite() { ox.max(0.0) } else { 0.0 };
        let oy = if oy.is_finite() { oy.max(0.0) } else { 0.0 };

        let anchor = interaction.active_anchor().unwrap_or_else(|| {
            ActiveAnchor::new(
                layout.plot_x + layout.plot_width * 0.5,
                layout.plot_y + layout.plot_height * 0.5,
            )
        });

        let transition_css = if props.transition_duration_ms == 0 {
            "transition: none;".to_owned()
        } else if props.animate_on_enter {
            format!(
                "transition: transform {}ms ease;",
                props.transition_duration_ms
            )
        } else {
            let prev_initial = *initial_anchor.peek();
            match prev_initial {
                None => {
                    initial_anchor.set(Some(anchor));
                }
                Some(init) if init != anchor => {
                    has_moved.set(true);
                }
                Some(_) => {}
            }
            if *has_moved.peek() {
                format!(
                    "transition: transform {}ms ease;",
                    props.transition_duration_ms
                )
            } else {
                "transition: none;".to_owned()
            }
        };

        let (tw, th) = (*measured_size.read()).unwrap_or(props.tooltip_size);
        let (tx, ty) = compute_tooltip_translation(
            anchor.x,
            anchor.y,
            tw,
            th,
            layout.plot_bounds(),
            props.gap,
        );
        let abs_x = ox + tx;
        let abs_y = oy + ty;

        format!(
            "position: absolute; left: 0; top: 0; transform: translate({abs_x:.1}px, {abs_y:.1}px); visibility: visible; {transition_css} pointer-events: none; z-index: 50;"
        )
    };

    rsx! {
        div {
            "data-chart-tooltip-anchor": "",
            class: "{anchor_class}",
            style: "{anchor_style}",
            onresize: move |evt: ResizeEvent| {
                let size = evt
                    .data()
                    .get_border_box_size()
                    .or_else(|_| evt.data().get_content_box_size());
                if let Ok(box_size) = size
                    && box_size.width.is_finite()
                    && box_size.height.is_finite()
                    && box_size.width > 0.0
                    && box_size.height > 0.0
                {
                    let next = (box_size.width, box_size.height);
                    let changed = match *measured_size.peek() {
                        Some((cw, ch)) => (cw - next.0).abs() >= 0.5 || (ch - next.1).abs() >= 0.5,
                        None => true,
                    };
                    if changed {
                        measured_size.set(Some(next));
                    }
                }
            },
            ..props.attributes,
            if is_active {
                {props.children}
            }
        }
    }
}
