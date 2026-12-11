use chartoxus::chartcore::{
    BarOrientation, ChartConfig, ChartDataset, ChartDatum, CurveKind, InteractionAction, PieSort,
    RadarGridShape, StackMode, TextAnchor,
};
use chartoxus::{
    Arc, Area, AxisTickFormat, Bars, CenterLabel, Chart, LabelItem, Labels, Pie, Points, RadarGrid,
    RadarSeries, Spline, Svg, use_chart,
};
use dioxus::prelude::*;

fn render_html(app: fn() -> Element) -> String {
    let mut vdom = VirtualDom::new(app);
    vdom.rebuild_in_place();
    dioxus_ssr::render(&vdom)
}

#[test]
fn bars_vertical_horizontal_negative_stacked_expand_per_datum_color_and_labels() {
    #[component]
    fn ActivateSeries() -> Element {
        let mut ctx = use_chart();
        use_effect(move || {
            ctx.dispatch(InteractionAction::LegendClick {
                series: "desktop".to_owned(),
            });
        });
        rsx! {}
    }

    #[component]
    fn VerticalDivergingApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Q1")
                .with_value("desktop", 120.0)
                .with_value("mobile", -45.0)
                .with_color("#ef4444"),
            ChartDatum::new("Q2")
                .with_value("desktop", 200.0)
                .with_value("mobile", 80.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("desktop", "Desktop", "#3b82f6")
            .with_series("mobile", "Mobile", "#10b981");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: Some("bars-v".to_owned()),
                initial_dimension: (420.0, 240.0),
                stack_mode: StackMode::None,
                ActivateSeries {}
                Svg {
                    Bars {
                        corner_radius: 4.0,
                        show_labels: true,
                        label_format: AxisTickFormat::Number,
                    }
                }
            }
        }
    }

    let mut vdom = VirtualDom::new(VerticalDivergingApp);
    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&vdom);

    assert!(html.contains("data-chart-bars"));
    assert!(html.contains(r#"data-negative="true""#));
    assert!(html.contains(r#"style="color: #ef4444;""#));
    assert!(html.contains(r#"fill="currentColor""#));
    assert!(html.contains(r#"fill-opacity="0.25""#));
    assert!(html.contains("data-chart-bar-label"));
    assert!(html.contains(">120<"));
    assert!(html.contains(">-45<"));
    assert!(!html.contains(r#"fill="var(--"#));

    #[component]
    fn HorizontalStackedExpandApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("North")
                .with_value("a", 30.0)
                .with_value("b", 70.0),
            ChartDatum::new("South")
                .with_value("a", 60.0)
                .with_value("b", 40.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("a", "A", "#2563eb")
            .with_series("b", "B", "#f59e0b");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                orientation: BarOrientation::Horizontal,
                stack_mode: StackMode::Expand,
                initial_dimension: (400.0, 220.0),
                Svg {
                    Bars {
                        corner_radius: 4.0,
                    }
                }
            }
        }
    }

    let h_html = render_html(HorizontalStackedExpandApp);
    assert_eq!(h_html.matches("data-chart-bar=").count(), 4);
    assert!(h_html.contains(r#"fill="currentColor""#));
}

#[test]
fn spline_curves_gaps_active_halo_and_band_aligned() {
    #[component]
    fn SetActiveIndex() -> Element {
        let mut ctx = use_chart();
        use_effect(move || {
            ctx.dispatch(InteractionAction::PointerHover {
                index: 1,
                series: None,
                anchor: None,
            });
        });
        rsx! {}
    }

    #[component]
    fn SplineGapAndComboApp() -> Element {
        // Row 1 omits "trend" to verify segmented gap splitting (multiple M commands).
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Jan")
                .with_value("sales", 100.0)
                .with_value("trend", 90.0),
            ChartDatum::new("Feb").with_value("sales", 160.0),
            ChartDatum::new("Mar")
                .with_value("sales", 140.0)
                .with_value("trend", 150.0),
            ChartDatum::new("Apr")
                .with_value("sales", 210.0)
                .with_value("trend", 200.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("sales", "Sales", "#3b82f6")
            .with_series("trend", "Trend", "#f97316");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (440.0, 240.0),
                SetActiveIndex {}
                Svg {
                    Bars {
                        series_keys: Some(vec!["sales".to_owned()]),
                    }
                    Spline {
                        series_keys: Some(vec!["sales".to_owned(), "trend".to_owned()]),
                        curve: CurveKind::MonotoneX,
                        show_dots: true,
                        show_active_halo: true,
                        band_aligned: true,
                    }
                }
            }
        }
    }

    let mut vdom = VirtualDom::new(SplineGapAndComboApp);
    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&vdom);

    assert!(html.contains("data-chart-splines"));
    assert!(html.contains("data-chart-spline-path"));
    assert!(html.contains(r#"stroke="currentColor""#));
    assert!(html.contains("data-chart-dot"));
    // Active halo renders double-circle (ring + dot) at active_index == 1 for "sales".
    assert!(html.contains("data-chart-active-halo-ring"));
    assert!(html.contains("data-chart-active-dot"));

    // Extract "trend" spline path `d="..."` and verify it has 2 `M` move commands (gap at index 1).
    let trend_tag = html
        .split("<path ")
        .filter_map(|seg| seg.split('>').next())
        .find(|tag| tag.contains("data-chart-spline-path") && tag.contains(r#"data-series="trend""#))
        .expect("trend spline path should render");
    let d_marker = r#"d=""#;
    let start = trend_tag
        .find(d_marker)
        .expect("trend spline path should have d attribute")
        + d_marker.len();
    let end = trend_tag[start..].find('"').expect("closing quote") + start;
    let d = &trend_tag[start..end];
    assert_eq!(
        d.matches('M').count(),
        2,
        "expected segmented gap path with 2 M commands, got d=`{d}`"
    );
}

#[test]
fn area_gradient_current_color_solid_and_expand() {
    #[component]
    fn AreaGradientApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Jan")
                .with_value("desktop", 186.0)
                .with_value("mobile", 80.0),
            ChartDatum::new("Feb")
                .with_value("desktop", 305.0)
                .with_value("mobile", 200.0),
            ChartDatum::new("Mar")
                .with_value("desktop", 237.0)
                .with_value("mobile", 120.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("desktop", "Desktop", "#3b82f6")
            .with_series("mobile", "Mobile", "#10b981");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: Some("area-grad".to_owned()),
                stack_mode: StackMode::Expand,
                initial_dimension: (420.0, 240.0),
                Svg {
                    Area {
                        gradient: true,
                        curve: CurveKind::Natural,
                        show_dots: true,
                    }
                }
            }
        }
    }

    let html = render_html(AreaGradientApp);
    assert!(html.contains("<defs>"));
    assert!(html.contains("<linearGradient"));
    assert!(html.contains(r#"id="cx-grad-area-grad-desktop-0""#));
    assert!(html.contains(r#"fill="url(#cx-grad-area-grad-desktop-0)""#));
    assert!(html.contains(r#"stop-color="currentColor""#));
    assert!(!html.contains(r#"stop-color="var(--"#));
    assert!(html.contains("data-chart-area-stroke"));
    assert!(html.contains("data-chart-dot"));

    #[component]
    fn AreaSolidApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
        ]);
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (360.0, 200.0),
                Svg {
                    Area {
                        gradient: false,
                        fill_opacity: 0.35,
                        curve: CurveKind::StepAfter,
                    }
                }
            }
        }
    }

    let solid_html = render_html(AreaSolidApp);
    assert!(!solid_html.contains("<linearGradient"));
    assert!(solid_html.contains(r#"fill="currentColor""#));
    assert!(solid_html.contains(r#"fill-opacity="0.35""#));
}

#[test]
fn points_standalone_and_active_halo() {
    #[component]
    fn ActivatePoint() -> Element {
        let mut ctx = use_chart();
        use_effect(move || {
            ctx.dispatch(InteractionAction::PointerHover {
                index: 0,
                series: None,
                anchor: None,
            });
        });
        rsx! {}
    }

    #[component]
    fn PointsApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("A").with_value("score", 42.0),
            ChartDatum::new("B"),
            ChartDatum::new("C").with_value("score", 88.0),
        ]);
        let cfg = ChartConfig::new().with_series("score", "Score", "#8b5cf6");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (360.0, 200.0),
                ActivatePoint {}
                Svg {
                    Points {
                        radius: 5.0,
                        band_aligned: true,
                        show_active_halo: true,
                    }
                }
            }
        }
    }

    let mut vdom = VirtualDom::new(PointsApp);
    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&vdom);

    assert!(html.contains("data-chart-points"));
    assert_eq!(html.matches("data-chart-point=").count(), 2);
    assert!(html.contains("data-chart-active-halo-ring"));
    assert!(html.contains(r#"data-active="true""#));
}

#[test]
fn pie_donut_active_expansion_multi_ring_and_arc_track() {
    #[component]
    fn ActivateSlice() -> Element {
        let mut ctx = use_chart();
        use_effect(move || {
            ctx.dispatch(InteractionAction::PointerHover {
                index: 0,
                series: None,
                anchor: None,
            });
        });
        rsx! {}
    }

    #[component]
    fn MultiRingPieAndArcApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Chrome")
                .with_value("desktop", 275.0)
                .with_value("mobile", 120.0),
            ChartDatum::new("Safari")
                .with_value("desktop", 200.0)
                .with_value("mobile", 160.0),
            ChartDatum::new("Firefox")
                .with_value("desktop", 187.0)
                .with_value("mobile", 90.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("chrome", "Chrome", "#3b82f6")
            .with_series("safari", "Safari", "#10b981")
            .with_series("firefox", "Firefox", "#f59e0b");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (320.0, 320.0),
                ActivateSlice {}
                Svg {
                    // Inner ring
                    Pie {
                        value_key: Some("mobile".to_owned()),
                        inner_radius: 36.0,
                        outer_radius: Some(64.0),
                        pad_angle_deg: 2.0,
                        corner_radius: 4.0,
                        sort: PieSort::Descending,
                    }
                    // Outer ring with active slice expansion and labels
                    Pie {
                        value_key: Some("desktop".to_owned()),
                        inner_radius: 72.0,
                        outer_radius: Some(100.0),
                        active_outer_radius_offset: 10.0,
                        show_labels: true,
                    }
                    Arc {
                        inner_radius: 110.0,
                        outer_radius: 120.0,
                        start_angle_deg: -90.0,
                        end_angle_deg: 90.0,
                        corner_radius: 4.0,
                        show_track: true,
                        track_start_angle_deg: Some(-90.0),
                        track_end_angle_deg: Some(90.0),
                    }
                    CenterLabel {
                        title: "662",
                        subtitle: Some("Visitors".to_owned()),
                    }
                }
            }
        }
    }

    let mut vdom = VirtualDom::new(MultiRingPieAndArcApp);
    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&vdom);

    assert_eq!(html.matches("data-chart-pie=").count(), 2);
    assert_eq!(html.matches("data-chart-pie-slice=").count(), 6);
    assert!(html.contains(r#"data-outer-radius="110.00""#));
    assert!(html.contains("data-chart-pie-label"));
    assert!(html.contains("data-chart-arc-track"));
    assert!(html.contains("data-chart-arc-fill"));
    assert!(html.contains("data-chart-center-title"));
    assert!(html.contains(">662<"));
    assert!(html.contains(">Visitors<"));
}

#[test]
fn radar_polygon_circle_series_and_labels() {
    #[component]
    fn RadarPolygonApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Jan")
                .with_value("desktop", 186.0)
                .with_value("mobile", 80.0),
            ChartDatum::new("Feb")
                .with_value("desktop", 305.0)
                .with_value("mobile", 200.0),
            ChartDatum::new("Mar")
                .with_value("desktop", 237.0)
                .with_value("mobile", 120.0),
            ChartDatum::new("Apr")
                .with_value("desktop", 273.0)
                .with_value("mobile", 190.0),
            ChartDatum::new("May")
                .with_value("desktop", 209.0)
                .with_value("mobile", 130.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("desktop", "Desktop", "#3b82f6")
            .with_series("mobile", "Mobile", "#10b981");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (320.0, 320.0),
                Svg {
                    RadarGrid {
                        levels: 4,
                        shape: RadarGridShape::Polygon,
                        show_spokes: true,
                        show_labels: true,
                    }
                    RadarSeries {
                        fill_opacity: 0.3,
                        stroke_width: 2.0,
                        show_dots: true,
                    }
                    Labels {
                        items: vec![
                            LabelItem::new(160.0, 24.0, "Overview")
                                .with_anchor(TextAnchor::Middle)
                                .with_color("#3b82f6"),
                        ],
                    }
                }
            }
        }
    }

    let poly_html = render_html(RadarPolygonApp);
    assert!(poly_html.contains(r#"data-grid-shape="polygon""#));
    assert_eq!(poly_html.matches("data-chart-radar-ring=").count(), 4);
    assert_eq!(poly_html.matches("data-chart-radar-spoke=").count(), 5);
    assert_eq!(poly_html.matches("data-chart-radar-label=").count(), 5);
    assert_eq!(poly_html.matches("data-chart-radar-polygon=").count(), 2);
    assert_eq!(poly_html.matches("data-chart-radar-dot=").count(), 10);
    assert!(poly_html.contains("data-chart-labels"));
    assert!(poly_html.contains(">Overview<"));

    #[component]
    fn RadarCircleApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("A").with_value("v", 50.0),
            ChartDatum::new("B").with_value("v", 80.0),
            ChartDatum::new("C").with_value("v", 65.0),
        ]);
        let cfg = ChartConfig::new().with_series("v", "V", "#3b82f6");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (300.0, 300.0),
                Svg {
                    RadarGrid {
                        levels: 3,
                        shape: RadarGridShape::Circle,
                        show_spokes: false,
                        show_labels: false,
                    }
                }
            }
        }
    }

    let circle_html = render_html(RadarCircleApp);
    assert!(circle_html.contains(r#"data-grid-shape="circle""#));
    assert_eq!(circle_html.matches("data-chart-radar-ring=").count(), 3);
    assert_eq!(circle_html.matches("data-chart-radar-spoke=").count(), 0);
    assert_eq!(circle_html.matches("data-chart-radar-label=").count(), 0);
}
