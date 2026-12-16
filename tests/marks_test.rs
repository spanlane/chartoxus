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

#[test]
fn axis_category_format_points_custom_dot_pie_active_zorder_and_arc_stroke() {
    use chartoxus::{
        Axis, AxisCategoryFormat, AxisPlacement, BarLabelSource, PieLabelPosition, PieLabelSource,
    };

    #[component]
    fn AxisFormatApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("January")
                .with_value("v", 10.0)
                .with_meta("short", "J1"),
            ChartDatum::new("February")
                .with_value("v", 20.0)
                .with_meta("short", "F2"),
        ]);
        let cfg = ChartConfig::new().with_series("january", "JanCfg", "#3b82f6");
        rsx! {
            div {
                Chart {
                    standalone: true,
                    dataset: Some(ds.clone()),
                    config: Some(cfg.clone()),
                    initial_dimension: (320.0, 180.0),
                    Svg {
                        Axis {
                            placement: AxisPlacement::Bottom,
                            category_format: AxisCategoryFormat::Truncate(3),
                        }
                    }
                }
                Chart {
                    standalone: true,
                    dataset: Some(ds.clone()),
                    config: Some(cfg.clone()),
                    initial_dimension: (320.0, 180.0),
                    Svg {
                        Axis {
                            placement: AxisPlacement::Bottom,
                            category_format: AxisCategoryFormat::ConfigLabel,
                        }
                    }
                }
                Chart {
                    standalone: true,
                    dataset: Some(ds),
                    config: Some(cfg),
                    initial_dimension: (320.0, 180.0),
                    Svg {
                        Axis {
                            placement: AxisPlacement::Bottom,
                            category_format: AxisCategoryFormat::MetaKey("short".to_owned()),
                        }
                    }
                }
            }
        }
    }

    let axis_html = render_html(AxisFormatApp);
    assert!(axis_html.contains(">Jan</text>"));
    assert!(axis_html.contains(">Feb</text>"));
    assert!(axis_html.contains(">JanCfg</text>"));
    assert!(axis_html.contains(">J1</text>"));
    assert!(axis_html.contains(">F2</text>"));

    #[component]
    fn PointsCustomApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("A").with_value("v", 10.0).with_color("#ef4444"),
            ChartDatum::new("B").with_value("v", 25.0).with_color("#10b981"),
        ]);
        let cfg = ChartConfig::new().with_series("v", "V", "#3b82f6");
        let dot_renderer = Callback::new(|(idx, x, y, color): (usize, f64, f64, String)| {
            rsx! {
                g {
                    "data-custom-dot": "{idx}",
                    style: "color: {color};",
                    circle { cx: "{x:.2}", cy: "{y:.2}", r: "5", fill: "currentColor" }
                }
            }
        });
        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (320.0, 180.0),
                Svg {
                    Points {
                        use_datum_colors: true,
                        dot_renderer: Some(dot_renderer),
                        show_labels: true,
                        label_source: BarLabelSource::Category,
                        label_offset: Some(10.0),
                    }
                }
            }
        }
    }

    let pts_html = render_html(PointsCustomApp);
    assert!(pts_html.contains(r#"data-custom-dot="0""#));
    assert!(pts_html.contains(r#"data-custom-dot="1""#));
    assert!(pts_html.contains(r#"data-chart-point-label="""#));
    assert!(pts_html.contains(">A</text>"));
    assert!(pts_html.contains(">B</text>"));

    #[component]
    fn PieZOrderAndArcApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Chrome").with_value("v", 100.0),
            ChartDatum::new("Safari").with_value("v", 200.0),
            ChartDatum::new("Firefox").with_value("v", 150.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("chrome", "Chrome", "#2563eb")
            .with_series("safari", "Safari", "#10b981")
            .with_series("firefox", "Firefox", "#f59e0b");
        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                initial_dimension: (300.0, 300.0),
                Svg {
                    Pie {
                        value_key: "v",
                        inner_radius: 40.0,
                        outer_radius: Some(80.0),
                        active_index: Some(0),
                        active_outer_radius_offset: 8.0,
                        active_ring_offsets: Some((12.0, 20.0)),
                        stroke_width: Some(2.0),
                        stroke_color: Some("#ffffff".to_owned()),
                        show_labels: true,
                        label_position: PieLabelPosition::Outside,
                        label_source: PieLabelSource::Category,
                        show_label_line: true,
                    }
                    Arc {
                        inner_radius: 50.0,
                        outer_radius: 70.0,
                        show_track: true,
                        track_inner_radius: Some(46.0),
                        track_outer_radius: Some(74.0),
                        stroke_width: Some(2.0),
                        stroke_color: Some("#ffffff".to_owned()),
                    }
                }
            }
        }
    }

    let pie_html = render_html(PieZOrderAndArcApp);
    // Active slice (index 0, Chrome) must be rendered AFTER non-active slices (Safari, Firefox).
    let pos_safari = pie_html.find(r#"data-label="Safari""#).expect("Safari slice");
    let pos_firefox = pie_html.find(r#"data-label="Firefox""#).expect("Firefox slice");
    let pos_chrome = pie_html.find(r#"data-label="Chrome""#).expect("Chrome active slice");
    assert!(
        pos_chrome > pos_safari && pos_chrome > pos_firefox,
        "Active pie slice must render last in DOM z-order"
    );
    assert_eq!(pie_html.matches("data-chart-pie-slice-stroke=").count(), 3);
    assert_eq!(pie_html.matches("data-chart-pie-active-halo=").count(), 1);
    assert_eq!(pie_html.matches("data-chart-pie-label-line=").count(), 3);
    assert_eq!(pie_html.matches("data-chart-arc-stroke=").count(), 1);
}

#[test]
fn track3_5_area_gradient_opacity_arc_track_radar_stroke_and_font_size_12() {
    use chartoxus::{Axis, AxisPlacement, Rule};

    #[component]
    fn Track35MarksApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
            ChartDatum::new("Mar").with_value("desktop", 150.0),
        ]);
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");

        rsx! {
            div {
                // 1. Area default gradient fill_opacity == 1.0 (no double-attenuation) & stroke_width == 1.0
                Chart {
                    standalone: true,
                    dataset: Some(ds.clone()),
                    config: Some(cfg.clone()),
                    id: Some("t35-area-grad-default".to_owned()),
                    initial_dimension: (360.0, 200.0),
                    Svg {
                        Axis { placement: AxisPlacement::Bottom }
                        Rule { y: Some(150.0), label: Some("Mid".to_owned()) }
                        Area { gradient: true }
                    }
                }
                // 2. Area with explicit gradient_fill_opacity = Some(0.4)
                Chart {
                    standalone: true,
                    dataset: Some(ds.clone()),
                    config: Some(cfg.clone()),
                    id: Some("t35-area-grad-custom".to_owned()),
                    initial_dimension: (360.0, 200.0),
                    Svg {
                        Area {
                            gradient: true,
                            gradient_fill_opacity: Some(0.4),
                        }
                    }
                }
                // 3. Arc default track_opacity == 1.0 and NaN fallback == 1.0
                Chart {
                    standalone: true,
                    dataset: Some(ds.clone()),
                    config: Some(cfg.clone()),
                    id: Some("t35-arc-track".to_owned()),
                    initial_dimension: (240.0, 240.0),
                    Svg {
                        Arc { show_track: true }
                        Arc { show_track: true, track_opacity: f64::NAN }
                    }
                }
                // 4. RadarSeries default stroke_width == 0.0 and NaN fallback == 0.0 -> stroke="none"
                Chart {
                    standalone: true,
                    dataset: Some(ds.clone()),
                    config: Some(cfg.clone()),
                    id: Some("t35-radar-stroke".to_owned()),
                    initial_dimension: (260.0, 260.0),
                    Svg {
                        RadarGrid {}
                        RadarSeries {}
                        RadarSeries { stroke_width: f64::NAN }
                        Labels {
                            items: vec![LabelItem::new(100.0, 20.0, "Tag")],
                        }
                    }
                }
            }
        }
    }

    let html = render_html(Track35MarksApp);
    // Area gradient default fill-opacity="1" and explicit gradient_fill_opacity="0.4"
    assert!(
        html.contains(r#"class="cx-area-fill""#) && html.contains(r#"fill-opacity="1""#),
        "Area with gradient=true must default to fill-opacity=\"1\""
    );
    assert!(
        html.contains(r#"fill-opacity="0.4""#),
        "Area with gradient_fill_opacity=Some(0.4) must emit fill-opacity=\"0.4\""
    );
    assert!(
        html.contains(r#"class="cx-area-stroke""#) && html.contains(r#"stroke-width="1""#),
        "Area default stroke_width must be 1"
    );
    // Arc track_opacity default & NaN fallback == 1
    let arc_tracks: Vec<&str> = html
        .split("<path ")
        .filter_map(|seg| seg.split('>').next())
        .filter(|tag| tag.contains(r#"class="cx-arc-track""#))
        .collect();
    assert_eq!(arc_tracks.len(), 2);
    assert!(
        arc_tracks.iter().all(|tag| tag.contains(r#"fill-opacity="1""#)),
        "Arc track default and NaN fallback must emit fill-opacity=\"1\"; got: {arc_tracks:?}"
    );
    // RadarSeries default & NaN fallback emit stroke="none"
    assert_eq!(
        html.matches(r#"class="cx-radar-polygon""#).count(),
        2
    );
    assert!(
        html.matches(r#"stroke="none""#).count() >= 2,
        "RadarSeries default and NaN stroke_width must emit stroke=\"none\""
    );
    // SVG typography updated to font-size="12" / "12.0"
    assert!(html.contains(r#"font-size="12""#));
    assert!(html.contains(r#"font-size="12.0""#));
    assert!(!html.contains(r#"font-size="11""#));
}

#[test]
fn track4_slice2_points_datum_color_guard_active_dot_stroke_and_pie_halo_radii() {
    #[component]
    fn PointsNoDatumColorApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Chrome")
                .with_value("visitors", 275.0)
                .with_color("#ef4444"),
            ChartDatum::new("Safari")
                .with_value("visitors", 200.0)
                .with_color("#10b981"),
        ]);
        let cfg = ChartConfig::new().with_series("visitors", "Visitors", "#3b82f6");
        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: "t4-pts-guard",
                initial_dimension: (300.0, 200.0),
                Svg {
                    Points {
                        use_datum_colors: false,
                        dot_stroke_width: Some(2.0),
                    }
                }
            }
        }
    }

    let html_guard = render_html(PointsNoDatumColorApp);
    assert!(
        html_guard.contains("var(--color-visitors"),
        "single-series Points with use_datum_colors=false must emit series color; got: {html_guard}"
    );
    assert!(
        !html_guard.contains("#ef4444") && !html_guard.contains("#10b981"),
        "single-series Points with use_datum_colors=false must NOT emit per-datum rainbow colors; got: {html_guard}"
    );
    assert!(
        html_guard.contains(r#"stroke="currentColor""#) && html_guard.contains(r#"stroke-width="2""#),
        "dot_stroke_width without dot_stroke_color must emit stroke=\"currentColor\"; got: {html_guard}"
    );

    #[component]
    fn PointsWithDatumColorAndCustomDotApp() -> Element {
        let mut ctx = chartoxus::provide_chart_context(
            ChartConfig::new().with_series("visitors", "Visitors", "#3b82f6"),
            ChartDataset::from_datums(vec![
                ChartDatum::new("Chrome")
                    .with_value("visitors", 275.0)
                    .with_color("#ef4444"),
                ChartDatum::new("Safari")
                    .with_value("visitors", 200.0)
                    .with_color("#10b981"),
            ]),
            Some("t4-pts-datum".to_owned()),
            (300.0, 200.0),
        );
        use_hook(move || {
            ctx.dispatch(InteractionAction::PointerHover {
                index: 0,
                series: None,
                anchor: None,
            });
        });

        let custom_dot = Callback::new(|(idx, px, py, _color): (usize, f64, f64, String)| {
            rsx! {
                rect {
                    "data-custom-dot": "{idx}",
                    x: "{px - 3.0:.2}",
                    y: "{py - 3.0:.2}",
                    width: "6",
                    height: "6",
                }
            }
        });

        rsx! {
            Chart {
                initial_dimension: (300.0, 200.0),
                Svg {
                    Points {
                        use_datum_colors: true,
                        radius: 3.0,
                        active_dot_radius: Some(6.0),
                        dot_stroke_width: Some(2.0),
                        dot_stroke_color: Some("#ffffff".to_owned()),
                    }
                    Points {
                        use_datum_colors: true,
                        radius: 3.0,
                        active_dot_radius: Some(6.0),
                        dot_renderer: Some(custom_dot),
                    }
                }
            }
        }
    }

    let html_datum = render_html(PointsWithDatumColorAndCustomDotApp);
    assert!(
        html_datum.contains("#ef4444") && html_datum.contains("#10b981"),
        "Points with use_datum_colors=true must emit per-datum colors; got: {html_datum}"
    );
    assert!(
        html_datum.contains(r#"data-chart-point-stroke="""#)
            && html_datum.contains(r#"style="color: #ffffff;""#),
        "dot_stroke_color must emit Blitz-safe sibling stroke circle; got: {html_datum}"
    );
    assert!(
        html_datum.contains(r#"data-custom-dot="0""#)
            && html_datum.contains(r#"data-chart-active-dot="""#)
            && html_datum.contains(r#"r="6.00""#),
        "Points with custom dot_renderer must render active dot overlay with active_dot_radius=6.00; got: {html_datum}"
    );

    #[component]
    fn PieHaloAndCenterLabelApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Jan").with_value("desktop", 186.0),
            ChartDatum::new("Feb").with_value("desktop", 305.0),
            ChartDatum::new("Mar").with_value("desktop", 237.0),
        ]);
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: "t4-pie-halo",
                initial_dimension: (300.0, 300.0),
                Svg {
                    Pie {
                        cx: Some(150.0),
                        cy: Some(150.0),
                        inner_radius: 60.0,
                        outer_radius: Some(90.0),
                        active_index: Some(0),
                        active_outer_radius_offset: 10.0,
                        active_ring_offsets: Some((12.0, 25.0)),
                    }
                    CenterLabel {
                        title: "728",
                        subtitle: "Visitors",
                        cx: Some(150.0),
                        cy: Some(150.0),
                    }
                    CenterLabel {
                        title: "1,830",
                        subtitle: "Visitors",
                        cx: Some(150.0),
                        cy: Some(150.0),
                        dy: Some(-16.0),
                        subtitle_dy: Some(20.0),
                    }
                }
            }
        }
    }

    let html_pie = render_html(PieHaloAndCenterLabelApp);
    let halo_tag = html_pie
        .split("<path ")
        .filter_map(|seg| seg.split('>').next())
        .find(|tag| tag.contains(r#"data-chart-pie-active-halo="""#))
        .expect("expected data-chart-pie-active-halo path");
    assert!(
        halo_tag.contains("A102,102") && halo_tag.contains("A115,115"),
        "Pie active_ring_offsets (12, 25) on base outer_radius=90 must render halo at radii 102..115 (not 112..125); got: {halo_tag}"
    );
    assert!(
        !halo_tag.contains("A112,112") && !halo_tag.contains("A125,125"),
        "Pie halo must NOT double-count active_outer_radius_offset; got: {halo_tag}"
    );
    // CenterLabel default: title_y = 150.00, subtitle_y = 174.00
    assert!(
        html_pie.contains(r#"data-chart-center-title="""#)
            && html_pie.contains(r#"y="150.00""#)
            && html_pie.contains(r#"y="174.00""#),
        "CenterLabel default must place title at cy (150.00) and subtitle at cy+24 (174.00); got: {html_pie}"
    );
    // CenterLabel with dy=-16, subtitle_dy=20: title_y = 134.00, subtitle_y = 154.00
    assert!(
        html_pie.contains(r#"y="134.00""#) && html_pie.contains(r#"y="154.00""#),
        "CenterLabel dy=-16, subtitle_dy=20 must place title at 134.00 and subtitle at 154.00; got: {html_pie}"
    );
}
