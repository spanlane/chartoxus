//! `<Labels>` positioned SVG label list and `<CenterLabel>` donut/radial
//! center text primitives.

use chartcore::{TextAnchor, sanitize_css_value};
use dioxus::prelude::*;

use crate::context::use_chart;
use crate::primitives::marks::merge_class;

/// A single positioned SVG text label rendered by [`Labels`].
#[derive(Clone, Debug, PartialEq)]
pub struct LabelItem {
    /// X coordinate in SVG canvas CSS pixels.
    pub x: f64,
    /// Y coordinate in SVG canvas CSS pixels.
    pub y: f64,
    /// Label text content.
    pub text: String,
    /// Horizontal SVG text anchor (default [`TextAnchor::Middle`]).
    pub anchor: TextAnchor,
    /// Optional CSS color override; defaults to `"var(--foreground, #111827)"`.
    pub color: Option<String>,
    /// Optional font size in CSS pixels (default `12.0`).
    pub font_size: Option<f64>,
}

impl LabelItem {
    /// Creates a centered [`LabelItem`] at `(x, y)` with `text`.
    #[must_use]
    pub fn new(x: f64, y: f64, text: impl Into<String>) -> Self {
        Self {
            x,
            y,
            text: text.into(),
            anchor: TextAnchor::Middle,
            color: None,
            font_size: None,
        }
    }

    /// Sets the horizontal text anchor.
    #[must_use]
    pub const fn with_anchor(mut self, anchor: TextAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Sets an explicit CSS color.
    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets an explicit font size in CSS pixels.
    #[must_use]
    pub const fn with_font_size(mut self, font_size: f64) -> Self {
        self.font_size = Some(font_size);
        self
    }
}

/// Properties for the [`Labels`] SVG primitive.
#[derive(Props, Clone, PartialEq)]
pub struct LabelsProps {
    /// Positioned text labels to render.
    #[props(default)]
    pub items: Vec<LabelItem>,
    /// Default font size in CSS pixels when an item leaves `font_size` unset (default `12.0`).
    #[props(default = 12.0)]
    pub font_size: f64,
    /// Additional CSS classes appended to `"cx-labels"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Renders a list of positioned SVG `<text>` labels (`style="color: ...;"` +
/// `fill="currentColor"`).
#[component]
pub fn Labels(props: LabelsProps) -> Element {
    if props.items.is_empty() {
        return rsx! {};
    }

    let default_fs = if props.font_size.is_finite() && props.font_size > 0.0 {
        props.font_size
    } else {
        12.0
    };
    let group_class = merge_class("cx-labels", props.class.as_deref());

    rsx! {
        g {
            "data-chart-labels": "",
            class: "{group_class}",
            for (idx, item) in props.items.iter().enumerate() {
                if item.x.is_finite() && item.y.is_finite() {
                    {
                        let color = item
                            .color
                            .as_deref()
                            .and_then(sanitize_css_value)
                            .unwrap_or_else(|| "var(--foreground, #111827)".to_owned());
                        let style = format!("color: {color};");
                        let fs = item
                            .font_size
                            .filter(|v| v.is_finite() && *v > 0.0)
                            .unwrap_or(default_fs);
                        let anchor = item.anchor.as_svg_attr();

                        rsx! {
                            text {
                                key: "label-{idx}",
                                "data-chart-label": "",
                                "data-index": "{idx}",
                                class: "cx-label",
                                x: "{item.x:.2}",
                                y: "{item.y:.2}",
                                text_anchor: "{anchor}",
                                dominant_baseline: "central",
                                font_size: "{fs:.1}",
                                style: "{style}",
                                fill: "currentColor",
                                "{item.text}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Properties for the [`CenterLabel`] SVG primitive.
#[derive(Props, Clone, PartialEq)]
pub struct CenterLabelProps {
    /// Primary title text (for example, `"1,125"`).
    #[props(into)]
    pub title: String,
    /// Optional secondary subtitle rendered below `title` (for example, `"Visitors"`).
    #[props(default, into)]
    pub subtitle: Option<String>,
    /// Center X coordinate in CSS pixels; defaults to `canvas_width * 0.5`.
    #[props(default)]
    pub cx: Option<f64>,
    /// Center Y coordinate in CSS pixels; defaults to `canvas_height * 0.5`.
    #[props(default)]
    pub cy: Option<f64>,
    /// Optional vertical offset in CSS pixels applied to `cy`.
    #[props(default)]
    pub dy: Option<f64>,
    /// Optional vertical offset in CSS pixels applied to `title` relative to `cy + dy` (default `0.0`).
    #[props(default)]
    pub title_dy: Option<f64>,
    /// Optional vertical offset in CSS pixels applied to `subtitle` relative to `title_y` (default `24.0`).
    #[props(default)]
    pub subtitle_dy: Option<f64>,
    /// Font size of `title` in CSS pixels (default `24.0`).
    #[props(default = 24.0)]
    pub title_font_size: f64,
    /// Font size of `subtitle` in CSS pixels (default `12.0`).
    #[props(default = 12.0)]
    pub subtitle_font_size: f64,
    /// SVG `dominant-baseline` applied to title and subtitle `<text>` nodes
    /// (default `"central"`).
    #[props(default = "central".to_owned(), into)]
    pub dominant_baseline: String,
    /// Additional CSS classes appended to `"cx-center-label"`.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Centered title + optional subtitle SVG label for donut and radial gauges.
///
/// Defaults `(cx, cy)` to the live canvas center from [`use_chart`].
#[component]
pub fn CenterLabel(props: CenterLabelProps) -> Element {
    let ctx = use_chart();
    let (w, h) = *ctx.canvas_size.read();
    let cx = props.cx.filter(|v| v.is_finite()).unwrap_or(w * 0.5);
    let base_cy = props.cy.filter(|v| v.is_finite()).unwrap_or(h * 0.5);
    let dy = props.dy.filter(|v| v.is_finite()).unwrap_or(0.0);
    let title_dy = props.title_dy.filter(|v| v.is_finite()).unwrap_or(0.0);
    let subtitle_dy = props.subtitle_dy.filter(|v| v.is_finite()).unwrap_or(24.0);

    let title_fs = if props.title_font_size.is_finite() && props.title_font_size > 0.0 {
        props.title_font_size
    } else {
        24.0
    };
    let subtitle_fs = if props.subtitle_font_size.is_finite() && props.subtitle_font_size > 0.0 {
        props.subtitle_font_size
    } else {
        12.0
    };

    let title_y = base_cy + dy + title_dy;
    let subtitle_y = title_y + subtitle_dy;
    let group_class = merge_class("cx-center-label", props.class.as_deref());
    let dominant_baseline = if props.dominant_baseline.trim().is_empty() {
        "central"
    } else {
        props.dominant_baseline.as_str()
    };

    rsx! {
        g {
            "data-chart-center-label": "",
            class: "{group_class}",
            text {
                "data-chart-center-title": "",
                class: "cx-center-title",
                x: "{cx:.2}",
                y: "{title_y:.2}",
                text_anchor: "middle",
                dominant_baseline: "{dominant_baseline}",
                font_size: "{title_fs:.1}",
                font_weight: "700",
                style: "color: var(--foreground, #111827);",
                fill: "currentColor",
                "{props.title}"
            }
            if let Some(ref sub) = props.subtitle {
                if !sub.trim().is_empty() {
                    text {
                        "data-chart-center-subtitle": "",
                        class: "cx-center-subtitle",
                        x: "{cx:.2}",
                        y: "{subtitle_y:.2}",
                        text_anchor: "middle",
                        dominant_baseline: "{dominant_baseline}",
                        font_size: "{subtitle_fs:.1}",
                        style: "color: var(--muted-foreground, #6b7280);",
                        fill: "currentColor",
                        "{sub}"
                    }
                }
            }
        }
    }
}
