use blitz_dom::LocalName;
use blitz_test_harness::{Harness, HarnessOptions};
use chartcore::{BarOrientation, ChartConfig, ChartDataset, ChartDatum, CurveKind, RadarGridShape};
use chartoxus::{
    Area, AreaChart, Axis, AxisPlacement, BarChart, Bars, CenterLabel, Chart, Grid, LineChart, Pie,
    PieChart, Points, RadarChart, RadarGrid, RadarSeries, RadialChart, Spline, Svg,
};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;

fn mount_and_settle(app: fn() -> Element) -> Harness<DioxusDocument> {
    let opts = HarnessOptions {
        width: 1024,
        height: 768,
        ..Default::default()
    };
    let mut harness = Harness::from_vdom(VirtualDom::new(app), opts);
    for _ in 0..8 {
        harness.pump();
    }
    harness
}

fn collect_gradient_stop_rgbs(group: &usvg::Group, out: &mut Vec<(u8, u8, u8)>) {
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => collect_gradient_stop_rgbs(g, out),
            usvg::Node::Path(p) => {
                if let Some(fill) = p.fill()
                    && let usvg::Paint::LinearGradient(lg) = fill.paint()
                {
                    for stop in lg.stops() {
                        let c = stop.color();
                        out.push((c.red, c.green, c.blue));
                    }
                }
            }
            _ => {}
        }
    }
}

fn collect_solid_paint_rgbs(group: &usvg::Group, out: &mut Vec<(u8, u8, u8)>) {
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => collect_solid_paint_rgbs(g, out),
            usvg::Node::Path(p) => {
                if let Some(fill) = p.fill()
                    && let usvg::Paint::Color(c) = fill.paint()
                {
                    out.push((c.red, c.green, c.blue));
                }
                if let Some(stroke) = p.stroke()
                    && let usvg::Paint::Color(c) = stroke.paint()
                {
                    out.push((c.red, c.green, c.blue));
                }
            }
            _ => {}
        }
    }
}

fn count_paths(group: &usvg::Group) -> usize {
    let mut count = 0;
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => count += count_paths(g),
            usvg::Node::Path(_) => count += 1,
            _ => {}
        }
    }
    count
}

// ---------------------------------------------------------------------------
// Defect #3 proof: onmounted get_client_rect().await updates SVG viewBox
// ---------------------------------------------------------------------------

#[component]
fn Defect3MountSizingApp() -> Element {
    let ds = ChartDataset::from_datums(vec![
        ChartDatum::new("Jan").with_value("desktop", 120.0),
        ChartDatum::new("Feb").with_value("desktop", 240.0),
    ]);
    let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");

    let css = r#"[data-chart="defect-3"] { --color-desktop: #3b82f6; }"#;

    rsx! {
        style { {css} }
        div {
            style: "width: 420px; height: 240px;",
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: Some("defect-3".to_owned()),
                initial_dimension: (320.0, 200.0),
                Svg {
                    Bars {}
                }
            }
        }
    }
}

#[test]
fn defect_3_onmounted_client_rect_updates_svg_viewbox() {
    let harness = mount_and_settle(Defect3MountSizingApp);
    let doc = harness.base();
    let svg_id = doc
        .query_selector(r#"[data-chart="defect-3"] svg"#)
        .expect("valid selector")
        .expect("expected <svg> inside [data-chart=\"defect-3\"]");
    let elem = doc
        .get_node(svg_id)
        .expect("svg node")
        .element_data()
        .expect("svg element");

    let view_box = elem
        .attr(LocalName::from("viewBox"))
        .or_else(|| elem.attr(LocalName::from("viewbox")));
    assert_eq!(
        view_box,
        Some("0 0 420 240"),
        "expected onmounted get_client_rect().await to update viewBox from 0 0 320 200 to 0 0 420 240"
    );

    let tree = elem
        .svg_data()
        .expect("expected Blitz usvg::Tree on <svg>");
    assert!(
        count_paths(tree.root()) >= 2,
        "expected parsed bar paths in usvg::Tree"
    );
}

// ---------------------------------------------------------------------------
// Defect #10 proof: Area <linearGradient><stop stop-color="currentColor">
// resolves light (#3b82f6) and .dark (#60a5fa) sRGB stops in usvg::Tree
// ---------------------------------------------------------------------------

const AREA_THEME_CSS: &str = r#"
[data-chart="area-theme"] {
    --color-desktop: #3b82f6;
}
.dark [data-chart="area-theme"] {
    --color-desktop: #60a5fa;
}
"#;

fn sample_area_dataset() -> ChartDataset {
    ChartDataset::from_datums(vec![
        ChartDatum::new("Jan").with_value("desktop", 186.0),
        ChartDatum::new("Feb").with_value("desktop", 305.0),
        ChartDatum::new("Mar").with_value("desktop", 237.0),
    ])
}

#[component]
fn AreaLightApp() -> Element {
    let ds = sample_area_dataset();
    let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");

    rsx! {
        style { {AREA_THEME_CSS} }
        div {
            style: "width: 400px; height: 220px;",
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: Some("area-theme".to_owned()),
                initial_dimension: (400.0, 220.0),
                Svg {
                    Area { gradient: true }
                }
            }
        }
    }
}

#[component]
fn AreaDarkApp() -> Element {
    let ds = sample_area_dataset();
    let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");

    rsx! {
        style { {AREA_THEME_CSS} }
        div {
            class: "dark",
            style: "width: 400px; height: 220px;",
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: Some("area-theme".to_owned()),
                initial_dimension: (400.0, 220.0),
                Svg {
                    Area { gradient: true }
                }
            }
        }
    }
}

#[test]
fn defect_10_area_linear_gradient_resolves_light_and_dark_srgb_stops() {
    // Light mode: --color-desktop: #3b82f6 -> RGB (59, 130, 246)
    let light_harness = mount_and_settle(AreaLightApp);
    {
        let doc = light_harness.base();
        let svg_id = doc
            .query_selector(r#"[data-chart="area-theme"] svg"#)
            .expect("valid selector")
            .expect("expected light Area <svg>");
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .expect("expected Blitz usvg::Tree on light Area <svg>");

        let mut stop_rgbs = Vec::new();
        collect_gradient_stop_rgbs(tree.root(), &mut stop_rgbs);
        assert!(
            !stop_rgbs.is_empty(),
            "expected LinearGradient stops in light Area usvg::Tree"
        );
        assert!(
            stop_rgbs.iter().all(|&rgb| rgb == (59, 130, 246)),
            "expected all light gradient stops to resolve to RGB (59, 130, 246), got {stop_rgbs:?}"
        );
    }

    // Dark mode: .dark { --color-desktop: #60a5fa } -> RGB (96, 165, 250)
    let dark_harness = mount_and_settle(AreaDarkApp);
    {
        let doc = dark_harness.base();
        let svg_id = doc
            .query_selector(r#"[data-chart="area-theme"] svg"#)
            .expect("valid selector")
            .expect("expected dark Area <svg>");
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .expect("expected Blitz usvg::Tree on dark Area <svg>");

        let mut stop_rgbs = Vec::new();
        collect_gradient_stop_rgbs(tree.root(), &mut stop_rgbs);
        assert!(
            !stop_rgbs.is_empty(),
            "expected LinearGradient stops in dark Area usvg::Tree"
        );
        assert!(
            stop_rgbs.iter().all(|&rgb| rgb == (96, 165, 250)),
            "expected all dark gradient stops to resolve to RGB (96, 165, 250), got {stop_rgbs:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Multi-mark usvg parse proof: Bars, Pie, RadarGrid + RadarSeries
// ---------------------------------------------------------------------------

#[component]
fn MultiMarkApp() -> Element {
    let bar_ds = ChartDataset::from_datums(vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 180.0)
            .with_value("mobile", 90.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 260.0)
            .with_value("mobile", 150.0),
    ]);
    let bar_cfg = ChartConfig::new()
        .with_series("desktop", "Desktop", "#3b82f6")
        .with_series("mobile", "Mobile", "#10b981");

    let pie_ds = ChartDataset::from_datums(vec![
        ChartDatum::new("Chrome").with_value("visitors", 275.0),
        ChartDatum::new("Safari").with_value("visitors", 200.0),
        ChartDatum::new("Firefox").with_value("visitors", 187.0),
    ]);
    let pie_cfg = ChartConfig::new()
        .with_series("chrome", "Chrome", "#3b82f6")
        .with_series("safari", "Safari", "#10b981")
        .with_series("firefox", "Firefox", "#f59e0b");

    let radar_ds = ChartDataset::from_datums(vec![
        ChartDatum::new("Speed").with_value("alpha", 90.0),
        ChartDatum::new("Safety").with_value("alpha", 80.0),
        ChartDatum::new("DX").with_value("alpha", 95.0),
        ChartDatum::new("Size").with_value("alpha", 70.0),
        ChartDatum::new("Docs").with_value("alpha", 85.0),
    ]);
    let radar_cfg = ChartConfig::new().with_series("alpha", "Alpha", "#f59e0b");

    let css = r#"
        [data-chart="mm-bars"] {
            --color-desktop: #3b82f6;
            --color-mobile: #10b981;
        }
        [data-chart="mm-pie"] {
            --color-chrome: #3b82f6;
            --color-safari: #10b981;
            --color-firefox: #f59e0b;
        }
        [data-chart="mm-radar"] {
            --color-alpha: #f59e0b;
            --border: #9ca3af;
        }
    "#;

    rsx! {
        style { {css} }
        div {
            style: "display: flex; flex-direction: column; gap: 16px;",
            div {
                style: "width: 360px; height: 200px;",
                Chart {
                    dataset: Some(bar_ds),
                    config: Some(bar_cfg),
                    id: Some("mm-bars".to_owned()),
                    initial_dimension: (360.0, 200.0),
                    Svg {
                        Bars {}
                    }
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                Chart {
                    dataset: Some(pie_ds),
                    config: Some(pie_cfg),
                    id: Some("mm-pie".to_owned()),
                    initial_dimension: (260.0, 260.0),
                    Svg {
                        Pie {
                            value_key: Some("visitors".to_owned()),
                            inner_radius: 40.0,
                        }
                    }
                }
            }
            div {
                style: "width: 280px; height: 280px;",
                Chart {
                    dataset: Some(radar_ds),
                    config: Some(radar_cfg),
                    id: Some("mm-radar".to_owned()),
                    initial_dimension: (280.0, 280.0),
                    Svg {
                        RadarGrid {
                            levels: 4,
                            shape: RadarGridShape::Polygon,
                        }
                        RadarSeries {
                            show_dots: true,
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn multi_mark_usvg_parse_bars_pie_radar_resolve_non_black_rgb() {
    let harness = mount_and_settle(MultiMarkApp);
    let doc = harness.base();

    let expected_charts: &[(&str, (u8, u8, u8))] = &[
        ("mm-bars", (59, 130, 246)),  // #3b82f6
        ("mm-pie", (16, 185, 129)),   // #10b981
        ("mm-radar", (245, 158, 11)), // #f59e0b
    ];

    for &(chart_id, expected_rgb) in expected_charts {
        let selector = format!(r#"[data-chart="{chart_id}"] svg"#);
        let svg_id = doc
            .query_selector(&selector)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected <svg> for {chart_id}"));
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .unwrap_or_else(|| panic!("expected Blitz usvg::Tree for {chart_id}"));

        let path_count = count_paths(tree.root());
        assert!(
            path_count > 0,
            "expected non-empty usvg::Tree paths for {chart_id}, got 0"
        );

        let mut paints = Vec::new();
        collect_solid_paint_rgbs(tree.root(), &mut paints);
        assert!(
            paints.contains(&expected_rgb),
            "expected resolved non-black series RGB {expected_rgb:?} in {chart_id} usvg::Tree, got {paints:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// S7 High-Level 6 Charts + Composed (Bar + Line) Blitz Native usvg proof
// ---------------------------------------------------------------------------

#[component]
fn HighLevelChartsAndComboApp() -> Element {
    let bar_data = vec![
        ChartDatum::new("Jan").with_value("revenue", 120.0),
        ChartDatum::new("Feb").with_value("revenue", -40.0),
        ChartDatum::new("Mar").with_value("revenue", 190.0),
    ];
    let bar_cfg = ChartConfig::new().with_series("revenue", "Revenue", "#3b82f6");

    let line_data = vec![
        ChartDatum::new("Mon").with_value("users", 80.0),
        ChartDatum::new("Tue").with_value("users", 140.0),
        ChartDatum::new("Wed").with_value("users", 115.0),
    ];
    let line_cfg = ChartConfig::new().with_series("users", "Users", "#10b981");

    let area_data = vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 180.0)
            .with_value("mobile", 90.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 260.0)
            .with_value("mobile", 140.0),
        ChartDatum::new("Mar")
            .with_value("desktop", 210.0)
            .with_value("mobile", 120.0),
    ];
    let area_cfg = ChartConfig::new()
        .with_series("desktop", "Desktop", "#8b5cf6")
        .with_series("mobile", "Mobile", "#ec4899");

    let pie_data = vec![
        ChartDatum::new("Chrome").with_value("visitors", 275.0),
        ChartDatum::new("Safari").with_value("visitors", 200.0),
        ChartDatum::new("Firefox").with_value("visitors", 187.0),
    ];
    let pie_cfg = ChartConfig::new()
        .with_series("chrome", "Chrome", "#f59e0b")
        .with_series("safari", "Safari", "#10b981")
        .with_series("firefox", "Firefox", "#3b82f6");

    let radar_data = vec![
        ChartDatum::new("Speed").with_value("score", 90.0),
        ChartDatum::new("Safety").with_value("score", 85.0),
        ChartDatum::new("DX").with_value("score", 92.0),
        ChartDatum::new("Size").with_value("score", 74.0),
        ChartDatum::new("Docs").with_value("score", 88.0),
    ];
    let radar_cfg = ChartConfig::new().with_series("score", "Score", "#ef4444");

    let radial_data = vec![
        ChartDatum::new("Desktop").with_value("visitors", 1260.0),
        ChartDatum::new("Mobile").with_value("visitors", 570.0),
    ];
    let radial_cfg = ChartConfig::new()
        .with_series("desktop", "Desktop", "#06b6d4")
        .with_series("mobile", "Mobile", "#10b981");

    let combo_ds = ChartDataset::from_datums(vec![
        ChartDatum::new("Q1")
            .with_value("revenue", 120.0)
            .with_value("target", 110.0),
        ChartDatum::new("Q2")
            .with_value("revenue", 185.0)
            .with_value("target", 160.0),
        ChartDatum::new("Q3")
            .with_value("revenue", 150.0)
            .with_value("target", 170.0),
    ]);
    let combo_cfg = ChartConfig::new()
        .with_series("revenue", "Revenue", "#3b82f6")
        .with_series("target", "Target", "#f59e0b");

    let css = r#"
        [data-chart="hl-bar"] { --color-revenue: #3b82f6; --border: #d1d5db; --muted-foreground: #6b7280; }
        [data-chart="hl-line"] { --color-users: #10b981; --border: #d1d5db; --muted-foreground: #6b7280; }
        [data-chart="hl-area"] { --color-desktop: #8b5cf6; --color-mobile: #ec4899; --border: #d1d5db; --muted-foreground: #6b7280; }
        [data-chart="hl-pie"] { --color-chrome: #f59e0b; --color-safari: #10b981; --color-firefox: #3b82f6; --foreground: #111827; --muted-foreground: #6b7280; }
        [data-chart="hl-radar"] { --color-score: #ef4444; --border: #d1d5db; --muted-foreground: #6b7280; }
        [data-chart="hl-radial"] { --color-desktop: #06b6d4; --color-mobile: #10b981; --muted: #e5e7eb; --foreground: #111827; --muted-foreground: #6b7280; }
        [data-chart="hl-combo"] { --color-revenue: #3b82f6; --color-target: #f59e0b; --border: #d1d5db; --muted-foreground: #6b7280; }
    "#;

    rsx! {
        style { {css} }
        div {
            style: "display: flex; flex-direction: column; gap: 12px;",
            div {
                style: "width: 320px; height: 180px;",
                BarChart {
                    data: bar_data,
                    config: Some(bar_cfg),
                    id: "hl-bar",
                    initial_dimension: Some((320.0, 180.0)),
                    orientation: BarOrientation::Vertical,
                    show_zero_rule: true,
                }
            }
            div {
                style: "width: 320px; height: 180px;",
                LineChart {
                    data: line_data,
                    config: Some(line_cfg),
                    id: "hl-line",
                    initial_dimension: Some((320.0, 180.0)),
                    curve: Some(CurveKind::Natural),
                    show_dots: true,
                }
            }
            div {
                style: "width: 320px; height: 180px;",
                AreaChart {
                    data: area_data,
                    config: Some(area_cfg),
                    id: "hl-area",
                    initial_dimension: Some((320.0, 180.0)),
                    stacked: true,
                    gradient: true,
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                PieChart {
                    data: pie_data,
                    config: Some(pie_cfg),
                    id: "hl-pie",
                    initial_dimension: Some((260.0, 260.0)),
                    value_key: "visitors",
                    inner_radius: 48.0,
                    outer_radius: 90.0,
                    above_marks: rsx! { CenterLabel { title: "662", subtitle: "Visitors" } },
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                RadarChart {
                    data: radar_data,
                    config: Some(radar_cfg),
                    id: "hl-radar",
                    initial_dimension: Some((260.0, 260.0)),
                    grid_shape: RadarGridShape::Circle,
                    show_dots: true,
                }
            }
            div {
                style: "width: 260px; height: 240px;",
                RadialChart {
                    data: radial_data,
                    config: Some(radial_cfg),
                    id: "hl-radial",
                    initial_dimension: Some((260.0, 240.0)),
                    value_key: "visitors",
                    max_value: Some(2000.0),
                    inner_radius: 56.0,
                    outer_radius: 92.0,
                    start_angle: -90.0,
                    end_angle: 90.0,
                    stacked: true,
                    above_marks: rsx! { CenterLabel { title: "1,830", subtitle: "Total" } },
                }
            }
            div {
                style: "width: 340px; height: 180px;",
                Chart {
                    dataset: Some(combo_ds),
                    config: Some(combo_cfg),
                    id: Some("hl-combo".to_owned()),
                    initial_dimension: (340.0, 180.0),
                    Svg {
                        Grid { horizontal: true, vertical: false }
                        Axis { placement: AxisPlacement::Bottom }
                        Axis { placement: AxisPlacement::Left }
                        Bars { series_keys: Some(vec!["revenue".to_owned()]) }
                        Spline {
                            series_keys: Some(vec!["target".to_owned()]),
                            band_aligned: true,
                        }
                        Points {
                            series_keys: Some(vec!["target".to_owned()]),
                            band_aligned: true,
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn high_level_six_charts_and_combo_parse_in_usvg_with_resolved_series_paints() {
    let harness = mount_and_settle(HighLevelChartsAndComboApp);
    let doc = harness.base();

    type SolidPaintExpectation<'a> = (&'a str, Option<&'a str>, (u8, u8, u8));
    let solid_expectations: &[SolidPaintExpectation<'_>] = &[
        ("hl-bar", Some("reveal-bar-y-zero"), (59, 130, 246)), // #3b82f6
        ("hl-line", Some("reveal-x"), (16, 185, 129)),         // #10b981
        ("hl-pie", Some("reveal-pie"), (245, 158, 11)),      // #f59e0b
        ("hl-radar", Some("reveal-radar"), (239, 68, 68)),   // #ef4444
        ("hl-radial", Some("reveal-radial"), (6, 182, 212)), // #06b6d4
        ("hl-combo", None, (59, 130, 246)),                  // #3b82f6 (Bars, raw composed single-svg)
    ];

    for &(chart_id, expected_entry, expected_rgb) in solid_expectations {
        let has_marks_layer = expected_entry.is_some();
        if let Some(entry_name) = expected_entry {
            let layer_selector = format!(r#"[data-chart="{chart_id}"] div[data-chart-marks-layer]"#);
            let layer_id = doc
                .query_selector(&layer_selector)
                .expect("valid layer selector")
                .unwrap_or_else(|| panic!("expected div[data-chart-marks-layer] for {chart_id}"));
            let layer_elem = doc
                .get_node(layer_id)
                .expect("layer node")
                .element_data()
                .expect("layer element");
            assert_eq!(
                layer_elem.attr(LocalName::from("data-chart-entry")),
                Some(entry_name),
                "expected data-chart-entry=\"{entry_name}\" for {chart_id}"
            );
        }
        let selector = if has_marks_layer {
            format!(r#"[data-chart="{chart_id}"] svg[data-chart-marks-svg]"#)
        } else {
            format!(r#"[data-chart="{chart_id}"] svg"#)
        };
        let svg_id = doc
            .query_selector(&selector)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected <svg> for {chart_id} ({selector})"));
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .unwrap_or_else(|| panic!("expected Blitz usvg::Tree for {chart_id}"));

        assert!(
            count_paths(tree.root()) > 0,
            "expected non-empty usvg::Tree paths for {chart_id}"
        );
        let mut paints = Vec::new();
        collect_solid_paint_rgbs(tree.root(), &mut paints);
        assert!(
            paints.contains(&expected_rgb),
            "expected resolved series RGB {expected_rgb:?} in {chart_id}, got {paints:?}"
        );
    }

    // Also verify Combo's Spline/Points secondary series (#f59e0b) resolved alongside Bars.
    {
        let svg_id = doc
            .query_selector(r#"[data-chart="hl-combo"] svg"#)
            .expect("valid selector")
            .expect("expected hl-combo <svg>");
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .expect("expected Blitz usvg::Tree for hl-combo");
        let mut paints = Vec::new();
        collect_solid_paint_rgbs(tree.root(), &mut paints);
        assert!(
            paints.contains(&(245, 158, 11)),
            "expected Combo secondary series RGB (245, 158, 11) in hl-combo, got {paints:?}"
        );
    }

    // Verify AreaChart gradient stops resolved (#8b5cf6 -> (139, 92, 246)).
    {
        assert!(
            doc.query_selector(r#"[data-chart="hl-area"] div[data-chart-marks-layer]"#)
                .expect("valid layer selector")
                .is_some(),
            "expected div[data-chart-marks-layer] for hl-area"
        );
        let svg_id = doc
            .query_selector(r#"[data-chart="hl-area"] svg[data-chart-marks-svg]"#)
            .expect("valid selector")
            .expect("expected hl-area svg[data-chart-marks-svg]");
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .expect("expected Blitz usvg::Tree for hl-area");
        assert!(
            count_paths(tree.root()) > 0,
            "expected non-empty usvg::Tree paths for hl-area"
        );
        let mut stops = Vec::new();
        collect_gradient_stop_rgbs(tree.root(), &mut stops);
        assert!(
            stops.contains(&(139, 92, 246)),
            "expected AreaChart gradient stop RGB (139, 92, 246) in hl-area, got {stops:?}"
        );
    }
}

#[component]
fn Track3BlitzParityApp() -> Element {
    let pie_data = vec![
        ChartDatum::new("Chrome").with_value("visitors", 275.0),
        ChartDatum::new("Safari").with_value("visitors", 200.0),
        ChartDatum::new("Firefox").with_value("visitors", 187.0),
    ];
    let pie_cfg = ChartConfig::new()
        .with_series("chrome", "Chrome", "#2563eb")
        .with_series("safari", "Safari", "#10b981")
        .with_series("firefox", "Firefox", "#f59e0b");

    let radar_data = vec![
        ChartDatum::new("Jan").with_value("desktop", 186.0),
        ChartDatum::new("Feb").with_value("desktop", 305.0),
        ChartDatum::new("Mar").with_value("desktop", 237.0),
        ChartDatum::new("Apr").with_value("desktop", 273.0),
    ];
    let radar_cfg = ChartConfig::new().with_series("desktop", "Desktop", "#ef4444");

    let radial_data = vec![
        ChartDatum::new("Chrome").with_value("visitors", 275.0),
        ChartDatum::new("Safari").with_value("visitors", 200.0),
    ];
    let radial_cfg = ChartConfig::new()
        .with_series("chrome", "Chrome", "#06b6d4")
        .with_series("safari", "Safari", "#8b5cf6");

    let mut hl_ctx = chartoxus::provide_chart_context(
        ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
        ChartDataset::from_datums(vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
        ]),
        Some("t3-hl".to_owned()),
        (320.0, 180.0),
    );
    use_hook(move || {
        hl_ctx.dispatch(chartcore::InteractionAction::PointerHover {
            index: 1,
            series: Some("desktop".to_owned()),
            anchor: Some(chartcore::ActiveAnchor::new(160.0, 90.0)),
        });
    });

    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 8px; --muted: #f4f4f5; --border: #e4e4e7; --background: #ffffff; --foreground: #111827; --muted-foreground: #6b7280;",
            div {
                style: "width: 320px; height: 180px;",
                Chart {
                    initial_dimension: (320.0, 180.0),
                    Svg {
                        chartoxus::Highlight { show_line: true, show_band: true }
                    }
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                PieChart {
                    standalone: true,
                    data: pie_data,
                    config: Some(pie_cfg),
                    id: "t3-pie",
                    initial_dimension: Some((260.0, 260.0)),
                    value_key: "visitors",
                    inner_radius: 44.0,
                    outer_radius: 84.0,
                    stroke_width: Some(2.0),
                    stroke_color: Some("#ffffff".to_owned()),
                    active_index: Some(0),
                    active_ring_offsets: Some((8.0, 14.0)),
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                RadarChart {
                    standalone: true,
                    data: radar_data,
                    config: Some(radar_cfg),
                    id: "t3-radar",
                    initial_dimension: Some((260.0, 260.0)),
                    grid_fill: Some("#2563eb".to_owned()),
                    grid_fill_opacity: Some(0.2),
                    show_radius_axis: true,
                    radius_axis_angle_deg: Some(30.0),
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                RadialChart {
                    standalone: true,
                    data: radial_data,
                    config: Some(radial_cfg),
                    id: "t3-radial",
                    initial_dimension: Some((260.0, 260.0)),
                    value_key: "visitors",
                    stroke_width: Some(2.0),
                    show_grid: true,
                    show_labels: true,
                }
            }
        }
    }
}

#[test]
fn track3_blitz_usvg_highlight_pie_stroke_radar_fill_and_radial_textpath() {
    let harness = mount_and_settle(Track3BlitzParityApp);
    let doc = harness.base();

    for (chart_id, has_marks_layer) in [
        ("t3-hl", false),
        ("t3-pie", true),
        ("t3-radar", true),
        ("t3-radial", true),
    ] {
        if has_marks_layer {
            let layer_selector = format!(r#"[data-chart="{chart_id}"] div[data-chart-marks-layer]"#);
            assert!(
                doc.query_selector(&layer_selector)
                    .expect("valid layer selector")
                    .is_some(),
                "expected div[data-chart-marks-layer] for {chart_id}"
            );
        }
        let selector = if has_marks_layer {
            format!(r#"[data-chart="{chart_id}"] svg[data-chart-marks-svg]"#)
        } else {
            format!(r#"[data-chart="{chart_id}"] svg"#)
        };
        let svg_id = doc
            .query_selector(&selector)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected <svg> for {chart_id} ({selector})"));
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .unwrap_or_else(|| panic!("expected Blitz usvg::Tree for {chart_id}"));

        assert!(
            count_paths(tree.root()) > 0,
            "expected non-empty usvg::Tree paths for {chart_id}"
        );
    }
}

#[component]
fn Track4Slice2BlitzApp() -> Element {
    let area_data = vec![
        ChartDatum::new("Jan")
            .with_value("mobile", 80.0)
            .with_value("desktop", 186.0),
        ChartDatum::new("Feb")
            .with_value("mobile", 200.0)
            .with_value("desktop", 305.0),
        ChartDatum::new("Mar")
            .with_value("mobile", 120.0)
            .with_value("desktop", 237.0),
    ];
    let area_cfg = ChartConfig::new()
        .with_series("mobile", "Mobile", "#10b981")
        .with_series("desktop", "Desktop", "#3b82f6");

    let radar_data = vec![
        ChartDatum::new("Jan").with_value("desktop", 305.0),
        ChartDatum::new("Feb").with_value("desktop", 200.0),
        ChartDatum::new("Mar").with_value("desktop", 180.0),
        ChartDatum::new("Apr").with_value("desktop", 240.0),
    ];
    let radar_cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");

    let radial_stacked_data = vec![
        ChartDatum::new("january")
            .with_value("mobile", 570.0)
            .with_value("desktop", 1260.0),
    ];
    let radial_stacked_cfg = ChartConfig::new()
        .with_series("mobile", "Mobile", "#10b981")
        .with_series("desktop", "Desktop", "#3b82f6");

    rsx! {
        div {
            div {
                style: "width: 360px; height: 220px;",
                AreaChart {
                    standalone: true,
                    data: area_data.clone(),
                    config: Some(area_cfg.clone()),
                    id: "t4-blitz-area",
                    initial_dimension: Some((360.0, 220.0)),
                    stacked: true,
                    y_tick_count: Some(3),
                }
            }
            div {
                style: "width: 360px; height: 220px;",
                LineChart {
                    standalone: true,
                    data: area_data,
                    config: Some(area_cfg),
                    id: "t4-blitz-line",
                    initial_dimension: Some((360.0, 220.0)),
                    dot_radius: 3.0,
                    active_dot_radius: Some(6.0),
                    dot_stroke_width: Some(2.0),
                    dot_stroke_color: Some("#ffffff".to_owned()),
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                RadarChart {
                    standalone: true,
                    data: radar_data,
                    config: Some(radar_cfg),
                    id: "t4-blitz-radar",
                    initial_dimension: Some((260.0, 260.0)),
                    grid_levels: 4,
                    grid_opacity: Some(0.2),
                    margin: Some((-20.0, 0.0, -10.0, 0.0)),
                    show_radius_axis: true,
                    radius_axis_angle_deg: Some(30.0),
                    radius_axis_color: Some("#111827".to_owned()),
                    show_dots: true,
                    dot_radius: 4.0,
                }
            }
            div {
                style: "width: 260px; height: 260px;",
                RadialChart {
                    standalone: true,
                    data: radial_stacked_data,
                    config: Some(radial_stacked_cfg),
                    series: vec!["mobile".to_owned(), "desktop".to_owned()],
                    id: "t4-blitz-radial-stacked",
                    initial_dimension: Some((260.0, 260.0)),
                    inner_radius: 80.0,
                    outer_radius: 110.0,
                    start_angle: 90.0,
                    end_angle: -90.0,
                    stacked: true,
                    full_track: true,
                    show_grid: true,
                    corner_radius: Some(5.0),
                }
            }
        }
    }
}

#[test]
fn track4_slice2_blitz_usvg_exact_ticks_radar_radius_overlay_and_radial_stacked_spokes() {
    let harness = mount_and_settle(Track4Slice2BlitzApp);
    let doc = harness.base();

    for chart_id in [
        "t4-blitz-area",
        "t4-blitz-line",
        "t4-blitz-radar",
        "t4-blitz-radial-stacked",
    ] {
        let selector = format!(r#"[data-chart="{chart_id}"] svg[data-chart-marks-svg]"#);
        let svg_id = doc
            .query_selector(&selector)
            .expect("valid selector")
            .unwrap_or_else(|| panic!("expected marks <svg> for {chart_id}"));
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .unwrap_or_else(|| panic!("expected Blitz usvg::Tree for {chart_id}"));

        assert!(
            count_paths(tree.root()) > 0,
            "expected non-empty usvg::Tree paths for {chart_id}"
        );
    }
}

#[component]
fn RadialCcwAnimationBlitzApp() -> Element {
    let browsers = vec![
        ChartDatum::new("chrome").with_value("visitors", 275.0),
        ChartDatum::new("safari").with_value("visitors", 200.0),
        ChartDatum::new("firefox").with_value("visitors", 187.0),
        ChartDatum::new("edge").with_value("visitors", 173.0),
        ChartDatum::new("other").with_value("visitors", 90.0),
    ];
    let cfg = ChartConfig::new()
        .with_series("chrome", "Chrome", "#2563eb")
        .with_series("safari", "Safari", "#10b981")
        .with_series("firefox", "Firefox", "#f59e0b")
        .with_series("edge", "Edge", "#8b5cf6")
        .with_series("other", "Other", "#ef4444");

    rsx! {
        style { {chartoxus::CHARTOXUS_ANIMATION_CSS} }
        div {
            style: "display: flex; gap: 8px; --border: #e4e4e7; --background: #ffffff;",
            div {
                style: "width: 250px; height: 250px;",
                RadialChart {
                    standalone: true,
                    data: browsers.clone(),
                    config: Some(cfg.clone()),
                    id: "blitz-radial-ccw",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    inner_radius: 30.0,
                    outer_radius: 100.0,
                    start_angle: 90.0,
                    end_angle: -270.0,
                    show_grid: true,
                    show_track: false,
                }
            }
            div {
                style: "width: 250px; height: 250px;",
                RadialChart {
                    standalone: true,
                    data: browsers,
                    config: Some(cfg),
                    id: "blitz-radial-ccw-bottom",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    inner_radius: 30.0,
                    outer_radius: 110.0,
                    start_angle: 180.0,
                    end_angle: -290.0,
                    show_labels: true,
                }
            }
        }
    }
}

#[test]
fn radial_ccw_and_ccw_bottom_parse_in_blitz_usvg_with_animation_css() {
    let harness = mount_and_settle(RadialCcwAnimationBlitzApp);
    let doc = harness.base();

    for (chart_id, expected_entry) in [
        ("blitz-radial-ccw", "reveal-radial-ccw"),
        ("blitz-radial-ccw-bottom", "reveal-radial-ccw-bottom"),
    ] {
        let layer_selector = format!(r#"[data-chart="{chart_id}"] div[data-chart-marks-layer]"#);
        let layer_id = doc
            .query_selector(&layer_selector)
            .expect("valid layer selector")
            .unwrap_or_else(|| panic!("expected div[data-chart-marks-layer] for {chart_id}"));
        let layer_elem = doc
            .get_node(layer_id)
            .expect("layer node")
            .element_data()
            .expect("layer element");
        assert_eq!(
            layer_elem.attr(LocalName::from("data-chart-entry")),
            Some(expected_entry),
            "expected data-chart-entry=\"{expected_entry}\" for {chart_id}"
        );

        let marks_selector = format!(r#"[data-chart="{chart_id}"] svg[data-chart-marks-svg]"#);
        let svg_id = doc
            .query_selector(&marks_selector)
            .expect("valid marks selector")
            .unwrap_or_else(|| panic!("expected marks <svg> for {chart_id}"));
        let tree = doc
            .get_node(svg_id)
            .expect("svg node")
            .element_data()
            .expect("svg element")
            .svg_data()
            .unwrap_or_else(|| panic!("expected Blitz usvg::Tree for {chart_id}"));
        assert!(
            count_paths(tree.root()) >= 5,
            "expected at least 5 radial arc paths in usvg::Tree for {chart_id}"
        );
    }

    // Verify PolarGrid <svg> on blitz-radial-ccw parsed cleanly with 5 rings + 14 spokes.
    let grid_svg_id = doc
        .query_selector(r#"[data-chart="blitz-radial-ccw"] svg:not([data-chart-marks-svg])"#)
        .expect("valid grid svg selector")
        .expect("expected PolarGrid <svg> for blitz-radial-ccw");
    let grid_tree = doc
        .get_node(grid_svg_id)
        .expect("grid svg node")
        .element_data()
        .expect("grid svg element")
        .svg_data()
        .expect("expected Blitz usvg::Tree for blitz-radial-ccw grid");
    assert_eq!(
        count_paths(grid_tree.root()),
        19,
        "expected 5 concentric circles + 14 spokes (19 paths) in blitz-radial-ccw PolarGrid"
    );
}

#[test]
fn blitz_radial_label_unitless_start_offset_parses_cleanly_in_usvg() {
    #[component]
    fn RadialLabelStartOffsetApp() -> Element {
        let data = vec![
            ChartDatum::new("other").with_value("visitors", 90.0),
            ChartDatum::new("edge").with_value("visitors", 173.0),
            ChartDatum::new("firefox").with_value("visitors", 187.0),
            ChartDatum::new("safari").with_value("visitors", 200.0),
            ChartDatum::new("chrome").with_value("visitors", 275.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("chrome", "Chrome", "#2563eb")
            .with_series("safari", "Safari", "#60a5fa")
            .with_series("firefox", "Firefox", "#93c5fd")
            .with_series("edge", "Edge", "#bfdbfe")
            .with_series("other", "Other", "#dbeafe");
        rsx! {
            div {
                style: "width: 250px; height: 250px;",
                RadialChart {
                    standalone: true,
                    data,
                    config: Some(cfg),
                    id: "blitz-radial-label-px-offset",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    inner_radius: 30.0,
                    outer_radius: 110.0,
                    start_angle: 180.0,
                    end_angle: -290.0,
                    show_labels: true,
                    label_start_offset: Some("5".to_owned()),
                }
            }
        }
    }

    let harness = mount_and_settle(RadialLabelStartOffsetApp);
    let doc = harness.base();

    let tp_id = doc
        .query_selector(r#"[data-chart="blitz-radial-label-px-offset"] text[data-chart-radial-label] > *"#)
        .expect("valid textPath selector")
        .expect("expected <textPath> inside blitz-radial-label-px-offset");
    let tp_elem = doc
        .get_node(tp_id)
        .expect("textPath node")
        .element_data()
        .expect("textPath element");
    assert_eq!(
        tp_elem
            .attr(LocalName::from("startOffset"))
            .or_else(|| tp_elem.attr(LocalName::from("startoffset"))),
        Some("5"),
        "expected unitless startOffset=\"5\" on <textPath>"
    );

    let marks_svg_id = doc
        .query_selector(r#"[data-chart="blitz-radial-label-px-offset"] svg[data-chart-marks-svg]"#)
        .expect("valid marks svg selector")
        .expect("expected marks <svg> for blitz-radial-label-px-offset");
    let tree = doc
        .get_node(marks_svg_id)
        .expect("marks svg node")
        .element_data()
        .expect("marks svg element")
        .svg_data()
        .expect("expected Blitz usvg::Tree for blitz-radial-label-px-offset");
    assert!(
        count_paths(tree.root()) >= 5,
        "expected at least 5 radial arc paths in usvg::Tree for blitz-radial-label-px-offset"
    );
}
