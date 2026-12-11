//! `<Rule>` domain-positioned SVG reference line primitive (for example, a
//! `y = Some(0.0)` zero baseline or threshold marker).

use chartcore::BarOrientation;
use dioxus::prelude::*;

use crate::context::use_chart;

/// Properties for [`Rule`].
#[derive(Props, Clone, PartialEq)]
pub struct RuleProps {
    /// Optional domain value along the X axis at which to draw a vertical rule.
    #[props(default)]
    pub x: Option<f64>,
    /// Optional domain value along the Y axis at which to draw a horizontal rule.
    #[props(default)]
    pub y: Option<f64>,
    /// Optional text label rendered alongside the reference line.
    #[props(default, into)]
    pub label: Option<String>,
    /// Optional SVG `stroke-dasharray` pattern (for example, `"4 4"`).
    #[props(default, into)]
    pub stroke_dasharray: Option<String>,
    /// Additional CSS classes appended to `"cx-rule"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Domain-positioned SVG reference line primitive.
#[component]
pub fn Rule(props: RuleProps) -> Element {
    let ctx = use_chart();
    let layout = *ctx.layout.read();
    let orientation = *ctx.orientation.read();
    let value_scale = ctx.linear_value_scale();

    let plot_x = layout.plot_x;
    let plot_y = layout.plot_y;
    let plot_x_end = plot_x + layout.plot_width;
    let plot_y_end = plot_y + layout.plot_height;

    let rule_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-rule {extra}"),
        _ => "cx-rule".to_owned(),
    };
    let dash = props.stroke_dasharray.clone().unwrap_or_default();

    let y_px = props.y.and_then(|val| {
        if !val.is_finite() {
            return None;
        }
        let mapped = match orientation {
            BarOrientation::Vertical => value_scale.map(val),
            BarOrientation::Horizontal => {
                let band_scale = ctx.category_band_scale(0.2, 0.1);
                band_scale
                    .center_index(val.round().max(0.0) as usize)
                    .unwrap_or(plot_y)
            }
        };
        mapped.is_finite().then_some(mapped)
    });

    let x_px = props.x.and_then(|val| {
        if !val.is_finite() {
            return None;
        }
        let mapped = match orientation {
            BarOrientation::Horizontal => value_scale.map(val),
            BarOrientation::Vertical => {
                let band_scale = ctx.category_band_scale(0.2, 0.1);
                band_scale
                    .center_index(val.round().max(0.0) as usize)
                    .unwrap_or(plot_x)
            }
        };
        mapped.is_finite().then_some(mapped)
    });

    if y_px.is_none() && x_px.is_none() {
        return rsx! {};
    }

    rsx! {
        g {
            "data-chart-rule": "",
            class: "{rule_class}",
            style: "color: var(--muted-foreground, #6b7280);",
            if let Some(y) = y_px {
                line {
                    "data-chart-rule-line": "horizontal",
                    x1: "{plot_x:.2}",
                    y1: "{y:.2}",
                    x2: "{plot_x_end:.2}",
                    y2: "{y:.2}",
                    stroke: "currentColor",
                    stroke_width: "1",
                    stroke_dasharray: if !dash.is_empty() { "{dash}" },
                }
                if let Some(ref text_label) = props.label {
                    text {
                        "data-chart-rule-label": "",
                        x: "{plot_x_end - 4.0:.2}",
                        y: "{y - 4.0:.2}",
                        fill: "currentColor",
                        font_size: "11",
                        text_anchor: "end",
                        "{text_label}"
                    }
                }
            }
            if let Some(x) = x_px {
                line {
                    "data-chart-rule-line": "vertical",
                    x1: "{x:.2}",
                    y1: "{plot_y:.2}",
                    x2: "{x:.2}",
                    y2: "{plot_y_end:.2}",
                    stroke: "currentColor",
                    stroke_width: "1",
                    stroke_dasharray: if !dash.is_empty() { "{dash}" },
                }
                if y_px.is_none() {
                    if let Some(ref text_label) = props.label {
                        text {
                            "data-chart-rule-label": "",
                            x: "{x + 4.0:.2}",
                            y: "{plot_y + 12.0:.2}",
                            fill: "currentColor",
                            font_size: "11",
                            text_anchor: "start",
                            "{text_label}"
                        }
                    }
                }
            }
        }
    }
}
