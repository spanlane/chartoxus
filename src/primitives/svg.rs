//! `<Svg>` canvas wrapper and Blitz-compatible `<SeriesLinearGradient>` helper.

use dioxus::prelude::*;

use crate::context::use_chart;

/// Properties for the [`Svg`] canvas wrapper primitive.
#[derive(Props, Clone, PartialEq)]
pub struct SvgProps {
    /// Additional CSS classes appended to `"cx-svg"`.
    #[props(default, into)]
    pub class: Option<String>,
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
    let (w, h) = *ctx.canvas_size.read();
    let svg_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-svg {extra}"),
        _ => "cx-svg".to_owned(),
    };
    let view_box = format!("0 0 {w} {h}");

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
