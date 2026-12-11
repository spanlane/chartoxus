use chartoxus::chartcore::{ChartConfig, ChartDataset, ChartDatum};
use chartoxus::{
    Axis, AxisPlacement, AxisTickFormat, Chart, Grid, KeyboardHitLayer, KeyboardHitTarget,
    PointerHitSpec, PointerOverlay, Rule, SeriesLinearGradient, Svg, use_chart,
};
use dioxus::prelude::*;

/// Defect #8: 7-digit Y values (`1_000_000.0`) expand `layout.padding.left > 48.0`,
/// and `<Axis edge_clamp: true>` anchors first tick `"start"` and last tick `"end"`.
#[test]
fn dynamic_y_padding_and_edge_clamped_x_axis() {
    #[component]
    fn LayoutProbe() -> Element {
        let ctx = use_chart();
        let left = ctx.layout.read().padding.left;
        rsx! {
            div { "data-pad-left": "{left:.2}" }
        }
    }

    #[component]
    fn App() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("January").with_value("revenue", 250_000.0),
            ChartDatum::new("February").with_value("revenue", 650_000.0),
            ChartDatum::new("March").with_value("revenue", 1_000_000.0),
        ]);
        let cfg = ChartConfig::new().with_series("revenue", "Revenue", "#3b82f6");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (480.0, 260.0),
                LayoutProbe {}
                Svg {
                    Grid { horizontal: true, stroke_dasharray: Some("3 3".to_owned()) }
                    Axis { placement: AxisPlacement::Left, format: AxisTickFormat::Number }
                    Axis {
                        placement: AxisPlacement::Bottom,
                        edge_clamp: true,
                        min_tick_spacing: 40.0,
                    }
                }
            }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    // Extract data-pad-left value and verify > 48.0 (Defect #8).
    let marker = r#"data-pad-left=""#;
    let start = html
        .find(marker)
        .expect("LayoutProbe should render data-pad-left")
        + marker.len();
    let end = html[start..].find('"').expect("closing quote") + start;
    let pad_left: f64 = html[start..end]
        .parse()
        .expect("data-pad-left should be numeric");
    assert!(
        pad_left > 48.0,
        "expected dynamic left padding > 48.0 for 1,000,000 Y label, got {pad_left}"
    );

    // First X-axis tick anchored "start", last tick anchored "end".
    assert!(
        html.contains(r#"text-anchor="start""#) && html.contains(">January<"),
        "expected first edge-clamped X tick to emit text-anchor=\"start\"; got: {html}"
    );
    assert!(
        html.contains(r#"text-anchor="end""#) && html.contains(">March<"),
        "expected last edge-clamped X tick to emit text-anchor=\"end\"; got: {html}"
    );
    assert!(
        html.contains(r#"text-anchor="middle""#) && html.contains(">February<"),
        "expected interior X tick to emit text-anchor=\"middle\"; got: {html}"
    );
}

/// Blitz Native & Web SVG invariants:
/// - `<SeriesLinearGradient>` emits `stop-color="currentColor"` + `style="color: ..."`
///   and NEVER `stop-color="var(...)"`.
/// - `<PointerOverlay>` is strictly childless.
/// - `<KeyboardHitLayer>` emits `pointer-events: none` `<button type="button" aria-label=...>`.
/// - `<Rule y: Some(0.0)>` renders a zero baseline on diverging data.
#[test]
fn blitz_svg_gradient_pointer_keyboard_and_rule_invariants() {
    #[component]
    fn App() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Q1").with_value("delta", -45.0),
            ChartDatum::new("Q2").with_value("delta", 80.0),
        ]);
        let cfg = ChartConfig::new().with_series("delta", "Delta", "var(--chart-1)");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: Some("inv-check".to_owned()),
                initial_dimension: (400.0, 220.0),
                Svg {
                    defs: rsx! {
                        SeriesLinearGradient {
                            id: "cx-grad-inv-delta-0",
                            color: "var(--color-delta, #3b82f6)",
                            top_opacity: 0.8,
                            bottom_opacity: 0.1,
                        }
                    },
                    Grid { horizontal: true, vertical: true }
                    Rule { y: Some(0.0), label: Some("Baseline".to_owned()) }
                }
                KeyboardHitLayer {
                    targets: vec![
                        KeyboardHitTarget {
                            datum_index: 0,
                            series_key: Some("delta".to_owned()),
                            label: "Q1: -45".to_owned(),
                            x: 50.0,
                            y: 12.0,
                            width: 150.0,
                            height: 180.0,
                            anchor_x: 125.0,
                            anchor_y: 100.0,
                        },
                    ],
                }
                PointerOverlay {
                    spec: PointerHitSpec::CartesianBand {
                        centers: vec![125.0, 275.0],
                        anchors: vec![(125.0, 100.0), (275.0, 60.0)],
                    },
                }
            }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    // Gradient Blitz invariant: stop-color="currentColor" + style="color: var(...);"
    assert!(
        html.contains(r#"stop-color="currentColor""#),
        "SeriesLinearGradient must emit stop-color=\"currentColor\"; got: {html}"
    );
    assert!(
        html.contains(r#"style="color: var(--color-delta, #3b82f6);""#),
        "SeriesLinearGradient must bind CSS color via style=\"color: ...;\"; got: {html}"
    );
    assert!(
        !html.contains(r#"stop-color="var("#),
        "SeriesLinearGradient must NEVER emit stop-color=\"var(...)\"; got: {html}"
    );

    // Rule zero baseline rendered.
    assert!(
        html.contains(r#"data-chart-rule-line="horizontal""#) && html.contains(">Baseline<"),
        "Rule must render horizontal zero baseline and label; got: {html}"
    );

    // PointerOverlay must be strictly childless: `<div data-chart-pointer-layer="" ...></div>`.
    let layer_start = html
        .find("data-chart-pointer-layer")
        .expect("PointerOverlay must render data-chart-pointer-layer");
    let tag_close = html[layer_start..]
        .find('>')
        .expect("opening div close")
        + layer_start;
    assert!(
        html[tag_close + 1..].starts_with("</div>"),
        "PointerOverlay must have zero child nodes; got: {}",
        &html[layer_start..html.len().min(tag_close + 40)]
    );

    // KeyboardHitLayer must render pointer-events: none <button type="button" aria-label=...>.
    assert!(
        html.contains(r#"<button"#)
            && html.contains(r#"type="button""#)
            && html.contains(r#"data-chart-hit-target"#)
            && html.contains(r#"aria-label="Q1: -45""#)
            && html.contains("pointer-events: none"),
        "KeyboardHitLayer must emit pointer-events: none button with aria-label; got: {html}"
    );
}
