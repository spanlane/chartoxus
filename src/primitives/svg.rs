//! `<Svg>` canvas wrapper and Blitz-compatible `<SeriesLinearGradient>` helper.

use dioxus::prelude::*;

use crate::context::use_chart;

/// Dual-host (Web WASM + Blitz Native) CSS entry animations targeting the HTML
/// marks wrapper `[data-chart-marks-layer]`.
///
/// Animating the HTML wrapper rather than the child `<svg>` directly avoids
/// Blitz `damage.rs` `CONSTRUCT_BOX` upgrades (zero per-frame `usvg` re-parses).
pub const CHARTOXUS_ANIMATION_CSS: &str = r#"@keyframes cx-reveal-x {
  from {
    clip-path: inset(0 100% 0 0);
  }
  to {
    clip-path: inset(0 0 0 0);
  }
}

@keyframes cx-reveal-bar-x {
  from {
    clip-path: inset(0 100% 0 0);
  }
  to {
    clip-path: inset(0 0 0 0);
  }
}

@keyframes cx-reveal-bar-y {
  from {
    clip-path: inset(100% 0 0 0);
  }
  to {
    clip-path: inset(0 0 0 0);
  }
}

@keyframes cx-reveal-radar {
  from {
    transform: scale(0);
    opacity: 0;
  }
  to {
    transform: scale(1);
    opacity: 1;
  }
}

@keyframes cx-reveal-sweep {
  0% {
    clip-path: polygon(50% 50%, 50% -50%, 50% -50%, 50% -50%, 50% -50%, 50% -50%, 50% -50%);
  }
  3.50% {
    clip-path: polygon(50% 50%, 50% -50%, 62.8% -50%, 62.8% -50%, 62.8% -50%, 62.8% -50%, 62.8% -50%);
  }
  7.69% {
    clip-path: polygon(50% 50%, 50% -50%, 91.4% -50%, 91.4% -50%, 91.4% -50%, 91.4% -50%, 91.4% -50%);
  }
  11.83% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% -50%, 150% -50%, 150% -50%, 150% -50%);
  }
  15.10% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 8.6%, 150% 8.6%, 150% 8.6%, 150% 8.6%);
  }
  18.00% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 50%, 150% 50%, 150% 50%, 150% 50%);
  }
  20.76% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 91.4%, 150% 91.4%, 150% 91.4%, 150% 91.4%);
  }
  23.50% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, 150% 150%, 150% 150%, 150% 150%);
  }
  26.33% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, 91.4% 150%, 91.4% 150%, 91.4% 150%);
  }
  29.33% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, 50% 150%, 50% 150%, 50% 150%);
  }
  32.59% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, 8.6% 150%, 8.6% 150%, 8.6% 150%);
  }
  36.22% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% 150%, -50% 150%);
  }
  40.35% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% 91.4%, -50% 91.4%);
  }
  45.18% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% 50%, -50% 50%);
  }
  51.04% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% 8.6%, -50% 8.6%);
  }
  58.54% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% -50%, -50% -50%);
  }
  69.28% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% -50%, 8.6% -50%);
  }
  78.00% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% -50%, 31% -50%);
  }
  88.00% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% -50%, 44.8% -50%);
  }
  95.00% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% -50%, 49.1% -50%);
  }
  100% {
    clip-path: polygon(50% 50%, 50% -50%, 150% -50%, 150% 150%, -50% 150%, -50% -50%, 50% -50%);
  }
}

@keyframes cx-reveal-sweep-ccw {
  0% {
    clip-path: polygon(50% 50%, 150% 50%, 150% 50%, 150% 50%, 150% 50%, 150% 50%, 150% 50%);
  }
  3.50% {
    clip-path: polygon(50% 50%, 150% 50%, 150% 37.2%, 150% 37.2%, 150% 37.2%, 150% 37.2%, 150% 37.2%);
  }
  7.69% {
    clip-path: polygon(50% 50%, 150% 50%, 150% 8.6%, 150% 8.6%, 150% 8.6%, 150% 8.6%, 150% 8.6%);
  }
  11.83% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, 150% -50%, 150% -50%, 150% -50%, 150% -50%);
  }
  15.10% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, 91.4% -50%, 91.4% -50%, 91.4% -50%, 91.4% -50%);
  }
  18.00% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, 50% -50%, 50% -50%, 50% -50%, 50% -50%);
  }
  20.76% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, 8.6% -50%, 8.6% -50%, 8.6% -50%, 8.6% -50%);
  }
  23.50% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% -50%, -50% -50%, -50% -50%);
  }
  26.33% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 8.6%, -50% 8.6%, -50% 8.6%);
  }
  29.33% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 50%, -50% 50%, -50% 50%);
  }
  32.59% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 91.4%, -50% 91.4%, -50% 91.4%);
  }
  36.22% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, -50% 150%, -50% 150%);
  }
  40.35% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 8.6% 150%, 8.6% 150%);
  }
  45.18% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 50% 150%, 50% 150%);
  }
  51.04% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 91.4% 150%, 91.4% 150%);
  }
  58.54% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 150% 150%, 150% 150%);
  }
  69.28% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 150% 150%, 150% 91.4%);
  }
  78.00% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 150% 150%, 150% 69%);
  }
  88.00% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 150% 150%, 150% 55.2%);
  }
  95.00% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 150% 150%, 150% 50.9%);
  }
  100% {
    clip-path: polygon(50% 50%, 150% 50%, 150% -50%, -50% -50%, -50% 150%, 150% 150%, 150% 50%);
  }
}

@keyframes cx-reveal-sweep-ccw-bottom {
  0% {
    clip-path: polygon(50% 50%, 50% 150%, 50% 150%, 50% 150%, 50% 150%, 50% 150%, 50% 150%);
  }
  3.50% {
    clip-path: polygon(50% 50%, 50% 150%, 62.8% 150%, 62.8% 150%, 62.8% 150%, 62.8% 150%, 62.8% 150%);
  }
  7.69% {
    clip-path: polygon(50% 50%, 50% 150%, 91.4% 150%, 91.4% 150%, 91.4% 150%, 91.4% 150%, 91.4% 150%);
  }
  11.83% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% 150%, 150% 150%, 150% 150%, 150% 150%);
  }
  15.10% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% 91.4%, 150% 91.4%, 150% 91.4%, 150% 91.4%);
  }
  18.00% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% 50%, 150% 50%, 150% 50%, 150% 50%);
  }
  20.76% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% 8.6%, 150% 8.6%, 150% 8.6%, 150% 8.6%);
  }
  23.50% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, 150% -50%, 150% -50%, 150% -50%);
  }
  26.33% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, 91.4% -50%, 91.4% -50%, 91.4% -50%);
  }
  29.33% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, 50% -50%, 50% -50%, 50% -50%);
  }
  32.59% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, 8.6% -50%, 8.6% -50%, 8.6% -50%);
  }
  36.22% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% -50%, -50% -50%);
  }
  40.35% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 8.6%, -50% 8.6%);
  }
  45.18% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 50%, -50% 50%);
  }
  51.04% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 91.4%, -50% 91.4%);
  }
  58.54% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 150%, -50% 150%);
  }
  69.28% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 150%, 8.6% 150%);
  }
  78.00% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 150%, 31% 150%);
  }
  88.00% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 150%, 44.8% 150%);
  }
  95.00% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 150%, 49.1% 150%);
  }
  100% {
    clip-path: polygon(50% 50%, 50% 150%, 150% 150%, 150% -50%, -50% -50%, -50% 150%, 50% 150%);
  }
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-x"] {
  animation: cx-reveal-x 1500ms ease 0ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-bar-x"] {
  animation: cx-reveal-bar-x 400ms ease 0ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-bar-y"] {
  animation: cx-reveal-bar-y 400ms ease 0ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-radar"] {
  transform-origin: 50% 50%;
  animation: cx-reveal-radar 1500ms ease 0ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-pie"] {
  animation: cx-reveal-sweep 1500ms linear 400ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-pie-ccw"] {
  animation: cx-reveal-sweep-ccw 1500ms linear 400ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-radial"] {
  animation: cx-reveal-sweep 1500ms linear 0ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-radial-ccw"] {
  animation: cx-reveal-sweep-ccw 1500ms linear 0ms backwards;
}

[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-radial-ccw-bottom"] {
  animation: cx-reveal-sweep-ccw-bottom 1500ms linear 0ms backwards;
}

@media (prefers-reduced-motion: reduce) {
  [data-chart-marks-layer][data-chart-entry] {
    animation: none;
  }
}
"#;

/// Properties for the [`Svg`] canvas wrapper primitive.
#[derive(Props, Clone, PartialEq)]
pub struct SvgProps {
    /// Additional CSS classes appended to `"cx-svg"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// When `true`, wraps `<svg data-chart-marks-svg>` inside an absolutely
    /// positioned HTML `<div data-chart-marks-layer>` overlay for Blitz-safe
    /// CSS entry transitions.
    #[props(default)]
    pub marks_overlay: bool,
    /// Optional entry animation preset (`"reveal-x"`, `"reveal-bar-x"`, `"reveal-bar-y"`,
    /// `"reveal-radar"`, `"reveal-pie"`, `"reveal-pie-ccw"`, `"reveal-radial"`,
    /// `"reveal-radial-ccw"`, `"reveal-radial-ccw-bottom"`).
    #[props(default)]
    pub entry_animation: Option<&'static str>,
    /// Enables the entry animation when `marks_overlay == true` (default `true`).
    #[props(default = true)]
    pub animate: bool,
    /// Optional `<defs>` content (for example, [`SeriesLinearGradient`] nodes).
    #[props(default = VNode::empty())]
    pub defs: Element,
    /// SVG mark, grid, axis, rule, and highlight children.
    #[props(default)]
    pub children: Element,
}

/// Responsive SVG canvas synchronized with [`ChartContext::canvas_size`](crate::context::ChartContext::canvas_size).
#[component]
pub fn Svg(props: SvgProps) -> Element {
    let ctx = use_chart();
    let has_live_document = use_hook(|| {
        try_consume_context::<std::rc::Rc<dyn dioxus::document::Document>>().is_some()
    });
    if ctx.should_defer_live_render(has_live_document) {
        return rsx! {};
    }
    let (w, h) = *ctx.canvas_size.read();
    let view_box = format!("0 0 {w} {h}");

    if props.marks_overlay {
        let marks_svg_class = match props.class.as_deref() {
            Some(extra) if !extra.trim().is_empty() => format!("cx-svg cx-marks-svg {extra}"),
            _ => "cx-svg cx-marks-svg".to_owned(),
        };
        let animate_attr = if props.animate { "true" } else { "false" };

        return rsx! {
            div {
                "data-chart-marks-layer": "",
                "data-chart-entry": props.entry_animation,
                "data-chart-animate": "{animate_attr}",
                class: "cx-marks-layer",
                style: "position: absolute; inset: 0; pointer-events: none; overflow: visible;",
                svg {
                    "data-chart-svg": "",
                    "data-chart-marks-svg": "",
                    class: "{marks_svg_class}",
                    view_box: "{view_box}",
                    width: "100%",
                    height: "100%",
                    style: "display: block; width: 100%; height: 100%; overflow: visible;",
                    defs {
                        {props.defs}
                    }
                    {props.children}
                }
            }
        };
    }

    let svg_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-svg {extra}"),
        _ => "cx-svg".to_owned(),
    };

    rsx! {
        svg {
            "data-chart-svg": "",
            class: "{svg_class}",
            view_box: "{view_box}",
            width: "100%",
            height: "100%",
            style: "display: block; overflow: visible;",
            defs {
                {props.defs}
            }
            {props.children}
        }
    }
}

/// Properties for [`SeriesLinearGradient`].
#[derive(Props, Clone, PartialEq)]
pub struct SeriesLinearGradientProps {
    /// Unique SVG gradient ID referenced via `fill="url(#{id})"`.
    #[props(into)]
    pub id: String,
    /// CSS color value (may be a CSS variable like `"var(--color-desktop)"`).
    ///
    /// Applied via `style="color: {color};"` paired with `stop-color="currentColor"`
    /// so Blitz Native's `usvg` serializer resolves CSS custom properties and
    /// `.dark` theme switches.
    #[props(into)]
    pub color: String,
    /// Stop opacity at the start (`5%`) of the gradient (default `0.8`).
    #[props(default = 0.8)]
    pub top_opacity: f64,
    /// Stop opacity at the end (`95%`) of the gradient (default `0.1`).
    #[props(default = 0.1)]
    pub bottom_opacity: f64,
    /// When `true`, runs horizontally (`x2="1" y2="0"`); otherwise vertically (`x2="0" y2="1"`).
    #[props(default)]
    pub horizontal: bool,
}

/// Blitz- and Web-compatible SVG `<linearGradient>` enforcing the
/// `style="color: {color};"` + `stop-color="currentColor"` invariant on every
/// `<stop>` element.
#[component]
pub fn SeriesLinearGradient(props: SeriesLinearGradientProps) -> Element {
    let x2 = if props.horizontal { "1" } else { "0" };
    let y2 = if props.horizontal { "0" } else { "1" };
    let top_op = if props.top_opacity.is_finite() {
        props.top_opacity.clamp(0.0, 1.0)
    } else {
        0.8
    };
    let bottom_op = if props.bottom_opacity.is_finite() {
        props.bottom_opacity.clamp(0.0, 1.0)
    } else {
        0.1
    };
    let stop_style = format!("color: {};", props.color);

    rsx! {
        linearGradient {
            id: "{props.id}",
            x1: "0",
            y1: "0",
            x2: "{x2}",
            y2: "{y2}",
            stop {
                offset: "5%",
                style: "{stop_style}",
                stop_color: "currentColor",
                stop_opacity: "{top_op}",
            }
            stop {
                offset: "95%",
                style: "{stop_style}",
                stop_color: "currentColor",
                stop_opacity: "{bottom_op}",
            }
        }
    }
}
