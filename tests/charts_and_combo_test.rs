use chartoxus::chartcore::{
    ActiveAnchor, BarOrientation, ChartConfig, ChartDataset, ChartDatum, CurveKind,
    InteractionAction, PieSort, RadarGridShape, StackMode,
};
use chartoxus::{
    AreaChart, Axis, AxisPlacement, AxisTickFormat, BarChart, Bars, CenterLabel, Chart, Grid,
    Highlight, KeyboardHitLayer, KeyboardHitTarget, LineChart, PieChart, PointerHitSpec,
    PointerOverlay, Points, RadarChart, RadialChart, Spline, Svg, TooltipAnchor,
    provide_chart_context, use_chart,
};
use dioxus::prelude::*;

fn render_settled(app: fn() -> Element) -> String {
    let mut vdom = VirtualDom::new(app);
    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    dioxus_ssr::render(&vdom)
}

#[component]
fn ActivateDatum(index: usize) -> Element {
    let mut ctx = use_chart();
    use_effect(move || {
        ctx.dispatch(InteractionAction::PointerHover {
            index,
            series: None,
            anchor: Some(ActiveAnchor::new(140.0, 90.0)),
        });
    });
    rsx! {}
}

#[component]
fn ActiveTooltipReadout() -> Element {
    let ctx = use_chart();
    let idx = ctx.active_index();
    let label = idx
        .and_then(|i| ctx.dataset.read().rows.get(i).map(|r| r.label.clone()))
        .unwrap_or_default();
    rsx! {
        div {
            "data-test-tooltip-body": "",
            "{label}"
        }
    }
}

#[test]
fn bar_chart_horizontal_and_negative_renders_zero_rule_and_adopts_outer_context() {
    #[component]
    fn HorizontalNegativeBarApp() -> Element {
        let data = vec![
            ChartDatum::new("North").with_value("delta", 42.0),
            ChartDatum::new("South").with_value("delta", -28.0),
            ChartDatum::new("West").with_value("delta", 64.0),
        ];
        let cfg = ChartConfig::new().with_series("delta", "Delta", "#3b82f6");

        rsx! {
            BarChart {
                data,
                config: Some(cfg),
                id: "bar-h-neg",
                initial_dimension: Some((440.0, 240.0)),
                orientation: BarOrientation::Horizontal,
                show_zero_rule: true,
                show_cursor: true,
                show_labels: true,
                y_tick_format: AxisTickFormat::Number,
                below_marks: rsx! { g { "data-slot-below": "" } },
                above_marks: rsx! {
                    g { "data-slot-above": "" }
                    ActivateDatum { index: 1 }
                },
                tooltip: rsx! { ActiveTooltipReadout {} },
                "data-custom-attr": "bar-ok",
            }
        }
    }

    let html = render_settled(HorizontalNegativeBarApp);
    assert!(html.contains(r#"class="cx-root cx-bar-chart""#));
    assert!(html.contains(r#"data-custom-attr="bar-ok""#));
    assert!(html.contains("data-chart-bars"));
    assert!(html.contains(r#"data-negative="true""#));
    assert!(html.contains(r#"data-chart-rule-line="vertical""#));
    assert!(html.contains("data-chart-highlight-band"));
    assert!(html.contains("data-chart-pointer-layer"));
    assert!(html.contains("data-chart-hit-target"));
    assert!(html.contains("data-slot-below"));
    assert!(html.contains("data-slot-above"));
    assert!(html.contains("data-chart-tooltip-anchor"));
    assert!(html.contains("South"));

    // Verify outer ChartContext dataset fallback when `data` prop is omitted.
    #[component]
    fn OuterContextBarApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Q1").with_value("rev", 100.0),
            ChartDatum::new("Q2").with_value("rev", -50.0),
        ]);
        let cfg = ChartConfig::new().with_series("rev", "Revenue", "#10b981");
        let _ctx = provide_chart_context(cfg, ds, Some("outer-bar".to_owned()), (400.0, 220.0));

        rsx! {
            BarChart {
                show_zero_rule: true,
            }
        }
    }

    let outer_html = render_settled(OuterContextBarApp);
    assert!(outer_html.contains(r#"data-chart="outer-bar""#));
    assert!(outer_html.contains("data-chart-bars"));
    assert!(outer_html.contains(r#"data-chart-rule-line="horizontal""#));
    assert!(outer_html.contains(r#"data-negative="true""#));
}

#[test]
fn area_chart_expand_100_percent_and_step_curve_renders_gradients_and_percent_axis() {
    #[component]
    fn AreaExpandStepApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan")
                .with_value("desktop", 180.0)
                .with_value("mobile", 120.0),
            ChartDatum::new("Feb")
                .with_value("desktop", 240.0)
                .with_value("mobile", 160.0),
            ChartDatum::new("Mar")
                .with_value("desktop", 210.0)
                .with_value("mobile", 190.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("desktop", "Desktop", "#3b82f6")
            .with_series("mobile", "Mobile", "#10b981");

        rsx! {
            AreaChart {
                data,
                config: Some(cfg),
                id: "area-expand",
                initial_dimension: Some((440.0, 240.0)),
                stack_mode: Some(StackMode::Expand),
                curve: Some(CurveKind::Step),
                gradient: true,
                grid_dashed: true,
                y_tick_format: AxisTickFormat::Percent,
                show_dots: true,
            }
        }
    }

    let html = render_settled(AreaExpandStepApp);
    assert!(html.contains(r#"class="cx-root cx-area-chart""#));
    assert!(html.contains("data-chart-areas"));
    assert!(html.contains("<linearGradient"));
    assert!(html.contains(r#"stop-color="currentColor""#));
    assert!(html.contains("100%"));
    assert!(html.contains(r#"stroke-dasharray="3 3""#));
    assert!(html.contains("data-chart-dot"));
    assert!(html.contains("data-chart-pointer-layer"));
    assert!(html.contains("data-chart-hit-target"));
    assert!(!html.contains(r#"stop-color="var(--"#));
}

#[test]
fn line_chart_natural_curve_with_active_cursor_and_tooltip() {
    #[component]
    fn LineNaturalApp() -> Element {
        let data = vec![
            ChartDatum::new("Mon").with_value("latency", 42.0),
            ChartDatum::new("Tue").with_value("latency", 55.0),
            ChartDatum::new("Wed").with_value("latency", 38.0),
            ChartDatum::new("Thu").with_value("latency", 61.0),
        ];
        let cfg = ChartConfig::new().with_series("latency", "Latency", "#8b5cf6");

        rsx! {
            LineChart {
                data,
                config: Some(cfg),
                id: "line-nat",
                initial_dimension: Some((440.0, 220.0)),
                curve: Some(CurveKind::Natural),
                show_dots: true,
                show_cursor: true,
                y_tick_format: AxisTickFormat::Suffix(" ms".to_owned()),
                above_marks: rsx! { ActivateDatum { index: 2 } },
                tooltip: rsx! { ActiveTooltipReadout {} },
            }
        }
    }

    let html = render_settled(LineNaturalApp);
    assert!(html.contains(r#"class="cx-root cx-line-chart""#));
    assert!(html.contains("data-chart-splines"));
    assert!(html.contains("data-chart-spline-path"));
    assert!(html.contains("data-chart-highlight-line"));
    assert!(html.contains("data-chart-active-dot"));
    assert!(html.contains("data-chart-tooltip-anchor"));
    assert!(html.contains("Wed"));
    assert!(html.contains(" ms"));
}

#[test]
fn pie_chart_active_slice_donut_with_center_label_in_above_marks() {
    #[component]
    fn PieDonutApp() -> Element {
        let data = vec![
            ChartDatum::new("Chrome").with_value("visitors", 275.0),
            ChartDatum::new("Safari").with_value("visitors", 200.0),
            ChartDatum::new("Firefox").with_value("visitors", 187.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("chrome", "Chrome", "#3b82f6")
            .with_series("safari", "Safari", "#10b981")
            .with_series("firefox", "Firefox", "#f59e0b");

        rsx! {
            PieChart {
                data,
                config: Some(cfg),
                id: "pie-donut",
                initial_dimension: Some((300.0, 260.0)),
                value_key: "visitors",
                inner_radius: 56.0,
                outer_radius: 96.0,
                pad_angle: 2.0,
                corner_radius: 4.0,
                sort: PieSort::Descending,
                active_outer_radius_offset: 10.0,
                show_labels: true,
                above_marks: rsx! {
                    CenterLabel {
                        title: "662",
                        subtitle: "Visitors",
                    }
                    ActivateDatum { index: 0 }
                },
                tooltip: rsx! { ActiveTooltipReadout {} },
            }
        }
    }

    let html = render_settled(PieDonutApp);
    assert!(html.contains(r#"class="cx-root cx-pie-chart""#));
    assert!(html.contains("data-chart-pie-slice"));
    assert!(html.contains(r#"data-active="true""#));
    assert!(html.contains(r#"data-outer-radius="106.00""#));
    assert!(html.contains("data-chart-center-label"));
    assert!(html.contains(">662<"));
    assert!(html.contains(">Visitors<"));
    assert!(html.contains("data-chart-pointer-layer"));
    assert!(html.contains("data-chart-hit-target"));
    assert!(html.contains("data-chart-tooltip-anchor"));
}

#[test]
fn radar_chart_circle_grid_and_dots() {
    #[component]
    fn RadarCircleApp() -> Element {
        let data = vec![
            ChartDatum::new("Speed")
                .with_value("v1", 80.0)
                .with_value("v2", 95.0),
            ChartDatum::new("Safety")
                .with_value("v1", 90.0)
                .with_value("v2", 92.0),
            ChartDatum::new("DX")
                .with_value("v1", 72.0)
                .with_value("v2", 88.0),
            ChartDatum::new("Size")
                .with_value("v1", 85.0)
                .with_value("v2", 78.0),
            ChartDatum::new("Docs")
                .with_value("v1", 65.0)
                .with_value("v2", 84.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("v1", "V1", "#3b82f6")
            .with_series("v2", "V2", "#f59e0b");

        rsx! {
            RadarChart {
                data,
                config: Some(cfg),
                id: "radar-circle",
                initial_dimension: Some((300.0, 280.0)),
                grid_levels: 4,
                grid_shape: RadarGridShape::Circle,
                show_grid: true,
                show_labels: true,
                show_dots: true,
            }
        }
    }

    let html = render_settled(RadarCircleApp);
    assert!(html.contains(r#"class="cx-root cx-radar-chart""#));
    assert!(html.contains(r#"data-grid-shape="circle""#));
    assert!(html.contains("data-chart-radar-ring"));
    assert!(html.contains("data-chart-radar-polygon"));
    assert!(html.contains("data-chart-radar-dot"));
    assert!(html.contains("Speed"));
    assert!(html.contains("data-chart-pointer-layer"));
    assert!(html.contains("data-chart-hit-target"));
}

#[test]
fn radial_chart_partial_semicircle_gauge_and_center_label() {
    #[component]
    fn RadialSemiGaugeApp() -> Element {
        let data = vec![
            ChartDatum::new("Desktop").with_value("visitors", 1260.0),
            ChartDatum::new("Mobile").with_value("visitors", 570.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("desktop", "Desktop", "#3b82f6")
            .with_series("mobile", "Mobile", "#10b981");

        rsx! {
            RadialChart {
                data,
                config: Some(cfg),
                id: "radial-semi",
                initial_dimension: Some((300.0, 260.0)),
                value_key: "visitors",
                max_value: Some(2000.0),
                inner_radius: 64.0,
                outer_radius: 102.0,
                start_angle: -90.0,
                end_angle: 90.0,
                show_track: true,
                stacked: true,
                hit_track: false,
                above_marks: rsx! {
                    CenterLabel {
                        title: "1,830",
                        subtitle: "Visitors",
                    }
                },
            }
        }
    }

    let html = render_settled(RadialSemiGaugeApp);
    assert!(html.contains(r#"class="cx-root cx-radial-chart""#));
    assert!(html.contains("data-chart-radial"));
    assert!(html.contains("data-chart-arc-track"));
    assert!(html.contains("data-chart-arc-fill"));
    assert!(html.contains("data-chart-center-label"));
    assert!(html.contains(">1,830<"));
    assert!(html.contains("data-chart-pointer-layer"));
    assert!(html.contains("data-chart-hit-target"));
}

#[test]
fn composed_combo_bar_and_line_shares_coordinate_space_and_interaction() {
    #[component]
    fn ComboBody() -> Element {
        let ctx = use_chart();
        let band = ctx.category_band_scale(0.2, 0.1);
        let value_scale = ctx.linear_value_scale();
        let layout = *ctx.layout.read();
        let dataset = ctx.dataset.read();

        let mut centers = Vec::new();
        let mut anchors = Vec::new();
        let mut targets = Vec::new();
        for (i, row) in dataset.rows.iter().enumerate() {
            if let Some(cx) = band.center_index(i) {
                let top_val = row
                    .try_value_for("revenue")
                    .unwrap_or(0.0)
                    .max(row.try_value_for("target").unwrap_or(0.0));
                let ay = value_scale.map(top_val);
                centers.push(cx);
                anchors.push((cx, ay));
                targets.push(KeyboardHitTarget {
                    datum_index: i,
                    series_key: None,
                    label: row.label.clone(),
                    x: (cx - band.bandwidth() * 0.5).max(layout.plot_x),
                    y: layout.plot_y,
                    width: band.bandwidth().max(8.0),
                    height: layout.plot_height.max(1.0),
                    anchor_x: cx,
                    anchor_y: ay,
                });
            }
        }

        let hit_spec = PointerHitSpec::CartesianBand { centers, anchors };

        rsx! {
            ActivateDatum { index: 1 }
            Svg {
                Grid { horizontal: true, vertical: false }
                Axis { placement: AxisPlacement::Bottom }
                Axis { placement: AxisPlacement::Left, format: AxisTickFormat::Prefix("$".to_owned()) }
                Highlight { show_line: true, show_band: true }
                Bars { series_keys: Some(vec!["revenue".to_owned()]) }
                Spline {
                    series_keys: Some(vec!["target".to_owned()]),
                    curve: CurveKind::MonotoneX,
                    band_aligned: true,
                    show_dots: false,
                }
                Points {
                    series_keys: Some(vec!["target".to_owned()]),
                    band_aligned: true,
                    radius: 4.0,
                }
            }
            PointerOverlay { spec: hit_spec }
            KeyboardHitLayer { targets }
            TooltipAnchor {
                ActiveTooltipReadout {}
            }
        }
    }

    #[component]
    fn ComboApp() -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Q1")
                .with_value("revenue", 120.0)
                .with_value("target", 110.0),
            ChartDatum::new("Q2")
                .with_value("revenue", 185.0)
                .with_value("target", 160.0),
            ChartDatum::new("Q3")
                .with_value("revenue", 150.0)
                .with_value("target", 170.0),
            ChartDatum::new("Q4")
                .with_value("revenue", 230.0)
                .with_value("target", 210.0),
        ]);
        let cfg = ChartConfig::new()
            .with_series("revenue", "Revenue", "#3b82f6")
            .with_series("target", "Target", "#f59e0b");

        rsx! {
            Chart {
                dataset: Some(ds),
                config: Some(cfg),
                id: Some("combo-bar-line".to_owned()),
                initial_dimension: (480.0, 260.0),
                ComboBody {}
            }
        }
    }

    let html = render_settled(ComboApp);
    assert!(html.contains(r#"data-chart="combo-bar-line""#));
    assert!(html.contains("data-chart-grid"));
    assert!(html.contains("data-chart-axis"));
    assert!(html.contains(r#"data-chart-bar=""#));
    assert!(html.contains(r#"data-series="revenue""#));
    assert!(html.contains("data-chart-spline-path"));
    assert!(html.contains(r#"data-series="target""#));
    assert!(html.contains("data-chart-point"));
    assert!(html.contains("data-chart-highlight"));
    assert!(html.contains("data-chart-pointer-layer"));
    assert!(html.contains("data-chart-hit-target"));
    assert!(html.contains("data-chart-tooltip-anchor"));
    assert!(html.contains("Q2"));
}

#[test]
fn reversed_cartesian_charts_reverse_x_scale_and_edge_clamp_anchors() {
    #[component]
    fn ReversedScaleProbe() -> Element {
        let ctx = use_chart();
        let reversed = *ctx.reversed.read();
        let band = ctx.category_band_scale(0.25, 0.1);
        let point = ctx.category_point_scale(0.0);
        let b0 = band.center_index(0).unwrap_or(0.0);
        let b5 = band.center_index(5).unwrap_or(0.0);
        let p0 = point.map_index(0).unwrap_or(0.0);
        let p5 = point.map_index(5).unwrap_or(0.0);
        rsx! {
            g {
                "data-probe-reversed": "{reversed}",
                "data-probe-band-desc": "{b0 > b5}",
                "data-probe-point-desc": "{p0 > p5}",
            }
        }
    }

    fn six_month_data() -> Vec<ChartDatum> {
        vec![
            ChartDatum::new("Jan").with_value("desktop", 186.0),
            ChartDatum::new("Feb").with_value("desktop", 305.0),
            ChartDatum::new("Mar").with_value("desktop", 237.0),
            ChartDatum::new("Apr").with_value("desktop", 73.0),
            ChartDatum::new("May").with_value("desktop", 209.0),
            ChartDatum::new("Jun").with_value("desktop", 214.0),
        ]
    }

    #[component]
    fn ReversedBarApp() -> Element {
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#2563eb");
        rsx! {
            BarChart {
                data: six_month_data(),
                config: Some(cfg),
                id: "bar-reversed",
                initial_dimension: Some((440.0, 240.0)),
                reversed: true,
                above_marks: rsx! { ReversedScaleProbe {} },
            }
        }
    }

    let bar_html = render_settled(ReversedBarApp);
    assert!(bar_html.contains(r#"data-probe-reversed="true""#));
    assert!(bar_html.contains(r#"data-probe-band-desc="true""#));
    assert!(bar_html.contains(r#"data-probe-point-desc="true""#));
    // Index 0 ("Jan") sits at right edge -> text-anchor="end";
    // Index 5 ("Jun") sits at left edge -> text-anchor="start".
    assert!(
        bar_html.contains(r#"text-anchor="end" dominant-baseline="auto">Jan</text>"#),
        "expected Jan to have text-anchor=\"end\" in reversed BarChart, got:\n{bar_html}"
    );
    assert!(
        bar_html.contains(r#"text-anchor="start" dominant-baseline="auto">Jun</text>"#),
        "expected Jun to have text-anchor=\"start\" in reversed BarChart, got:\n{bar_html}"
    );

    #[component]
    fn ReversedAreaAndLineApp() -> Element {
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#2563eb");
        rsx! {
            div {
                AreaChart {
                    data: six_month_data(),
                    config: Some(cfg.clone()),
                    id: "area-reversed",
                    initial_dimension: Some((440.0, 240.0)),
                    reversed: true,
                    above_marks: rsx! { ReversedScaleProbe {} },
                }
                LineChart {
                    data: six_month_data(),
                    config: Some(cfg),
                    id: "line-reversed",
                    initial_dimension: Some((440.0, 240.0)),
                    reversed: true,
                    above_marks: rsx! { ReversedScaleProbe {} },
                }
            }
        }
    }

    let combo_html = render_settled(ReversedAreaAndLineApp);
    assert_eq!(combo_html.matches(r#"data-probe-reversed="true""#).count(), 2);
    assert_eq!(combo_html.matches(r#"data-probe-band-desc="true""#).count(), 2);
    assert_eq!(combo_html.matches(r#"data-probe-point-desc="true""#).count(), 2);
    assert_eq!(
        combo_html
            .matches(r#"text-anchor="end" dominant-baseline="auto">Jan</text>"#)
            .count(),
        2
    );
    assert_eq!(
        combo_html
            .matches(r#"text-anchor="start" dominant-baseline="auto">Jun</text>"#)
            .count(),
        2
    );
}

#[test]
fn track3_bar_line_pie_radar_radial_additive_contracts() {
    use chartoxus::{
        AxisCategoryFormat, BarCornerMode, BarLabelSource, PieLabelPosition, PieSecondaryRing,
    };

    // 1. BarChart: BarCornerMode::All, active_index dashed stroke, inside_label_source,
    //    and cursor precedence (tooltip_cursor = Some(false) overrides show_cursor = true).
    #[component]
    fn BarTrack3App() -> Element {
        let mut ctx = chartoxus::provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#2563eb"),
            ChartDataset::from_datums(vec![
                ChartDatum::new("January").with_value("desktop", 120.0),
                ChartDatum::new("February").with_value("desktop", 210.0),
            ]),
            Some("bar-t3".to_owned()),
            (400.0, 220.0),
        );
        use_hook(move || {
            ctx.set_tooltip_cursor(Some(false));
            ctx.dispatch(InteractionAction::PointerHover {
                index: 0,
                series: Some("desktop".to_owned()),
                anchor: Some(ActiveAnchor::new(120.0, 100.0)),
            });
        });

        rsx! {
            BarChart {
                show_cursor: true,
                corner_mode: BarCornerMode::All,
                active_index: Some(1),
                active_fill_opacity: Some(0.8),
                active_stroke_width: Some(2.0),
                active_stroke_dasharray: Some("4 4".to_owned()),
                active_stroke_dashoffset: Some(4.0),
                show_labels: true,
                label_source: BarLabelSource::Value,
                inside_label_source: Some(BarLabelSource::Category),
                x_category_format: AxisCategoryFormat::Truncate(3),
            }
        }
    }

    let bar_html = render_settled(BarTrack3App);
    assert!(
        !bar_html.contains("data-chart-highlight-band"),
        "BarChart must honor tooltip_cursor=Some(false) even when show_cursor=true; got: {bar_html}"
    );
    assert!(bar_html.contains("data-chart-bar-active-stroke"));
    assert!(bar_html.contains(r#"stroke-dasharray="4 4""#));
    assert!(bar_html.contains("data-chart-bar-inside-label"));
    assert!(bar_html.contains(">Jan</text>"));

    // 2. LineChart: mounts <Points> when show_dots / show_labels / dot_renderer is active,
    //    without double-rendering <Spline> dots.
    #[component]
    fn LineTrack3App() -> Element {
        let dot_renderer = Callback::new(|(idx, x, y, color): (usize, f64, f64, String)| {
            rsx! {
                g {
                    "data-line-custom-dot": "{idx}",
                    style: "color: {color};",
                    circle { cx: "{x:.2}", cy: "{y:.2}", r: "4", fill: "currentColor" }
                }
            }
        });
        rsx! {
            LineChart {
                data: vec![
                    ChartDatum::new("Jan").with_value("desktop", 100.0),
                    ChartDatum::new("Feb").with_value("desktop", 180.0),
                ],
                config: Some(ChartConfig::new().with_series("desktop", "Desktop", "#10b981")),
                id: "line-t3",
                initial_dimension: Some((360.0, 200.0)),
                show_dots: true,
                dot_renderer: Some(dot_renderer),
                show_labels: true,
            }
        }
    }

    let line_html = render_settled(LineTrack3App);
    assert_eq!(line_html.matches("data-line-custom-dot=").count(), 2);
    assert_eq!(line_html.matches("data-chart-point-label=").count(), 2);
    assert_eq!(
        line_html.matches("data-chart-dot=").count(),
        0,
        "Spline must not double-render dots when LineChart mounts Points"
    );

    // 3. PieChart: dual-currentColor stroke, secondary_rings, active_ring_offsets, CenterLabel::dy.
    #[component]
    fn PieTrack3App() -> Element {
        rsx! {
            PieChart {
                data: vec![
                    ChartDatum::new("Jan")
                        .with_value("desktop", 100.0)
                        .with_value("mobile", 80.0),
                    ChartDatum::new("Feb")
                        .with_value("desktop", 150.0)
                        .with_value("mobile", 120.0),
                ],
                config: Some(
                    ChartConfig::new()
                        .with_series("desktop", "Desktop", "#2563eb")
                        .with_series("mobile", "Mobile", "#10b981"),
                ),
                id: "pie-t3",
                initial_dimension: Some((300.0, 300.0)),
                value_key: "desktop",
                inner_radius: 0.0,
                outer_radius: 55.0,
                stroke_width: Some(2.0),
                active_index: Some(0),
                active_ring_offsets: Some((6.0, 12.0)),
                label_position: PieLabelPosition::Outside,
                secondary_rings: vec![PieSecondaryRing {
                    value_key: "mobile".to_owned(),
                    inner_radius: 65.0,
                    outer_radius: 90.0,
                    stroke_width: Some(2.0),
                    ..PieSecondaryRing::default()
                }],
                above_marks: rsx! { CenterLabel { title: "250", dy: Some(-8.0) } },
            }
        }
    }

    let pie_html = render_settled(PieTrack3App);
    assert_eq!(pie_html.matches("data-chart-pie=").count(), 2);
    assert_eq!(pie_html.matches("data-chart-pie-slice-stroke=").count(), 4);
    assert_eq!(pie_html.matches("data-chart-pie-active-halo=").count(), 1);
    // 2 rings x 2 datums = 4 distinct keyboard hit targets (no key collisions).
    assert_eq!(pie_html.matches("data-chart-hit-target=").count(), 4);

    // 4. RadarChart: show_grid=false still keeps perimeter labels; grid_fill + radius axis.
    #[component]
    fn RadarTrack3App() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 120.0),
            ChartDatum::new("Feb").with_value("desktop", 180.0),
            ChartDatum::new("Mar").with_value("desktop", 150.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#2563eb");
        rsx! {
            div {
                RadarChart {
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    id: "radar-no-grid",
                    initial_dimension: Some((280.0, 280.0)),
                    show_grid: false,
                    show_labels: true,
                }
                RadarChart {
                    data,
                    config: Some(cfg),
                    id: "radar-fill-radius",
                    initial_dimension: Some((280.0, 280.0)),
                    grid_fill: Some("#2563eb".to_owned()),
                    grid_fill_opacity: Some(0.2),
                    custom_radii: Some(vec![30.0, 60.0, 90.0]),
                    show_radius_axis: true,
                    radius_axis_angle_deg: Some(30.0),
                }
            }
        }
    }

    let radar_html = render_settled(RadarTrack3App);
    // Both radar charts render 3 perimeter labels = 6 total, even though first has show_grid=false.
    assert_eq!(radar_html.matches("data-chart-radar-label=").count(), 6);
    assert_eq!(radar_html.matches("data-chart-radar-grid-fill=").count(), 1);
    assert_eq!(radar_html.matches("data-chart-radar-ring=").count(), 3);
    assert!(radar_html.contains("data-chart-radar-radius-tick="));

    // 5. RadialChart: show_grid + show_labels with <textPath href="#...">.
    #[component]
    fn RadialTrack3App() -> Element {
        rsx! {
            RadialChart {
                data: vec![
                    ChartDatum::new("Chrome").with_value("visitors", 275.0),
                    ChartDatum::new("Safari").with_value("visitors", 200.0),
                ],
                config: Some(ChartConfig::new().with_series("visitors", "Visitors", "#2563eb")),
                id: "radial-t3",
                initial_dimension: Some((280.0, 280.0)),
                value_key: "visitors",
                corner_radius: Some(8.0),
                ring_gap: Some(6.0),
                stroke_width: Some(2.0),
                show_grid: true,
                show_labels: true,
            }
        }
    }

    let radial_html = render_settled(RadialTrack3App);
    assert!(radial_html.contains("data-chart-radial-grid="));
    assert!(radial_html.contains("data-chart-radial-label="));
    assert!(radial_html.contains(r##"href="#cx-radial-label-radial-t3-0""##));
    assert!(radial_html.contains("data-chart-arc-stroke="));
}

#[test]
fn track3_5_polish_marks_layer_point_scale_active_dot_and_defaults() {
    use chartoxus::CHARTOXUS_ANIMATION_CSS;

    assert!(CHARTOXUS_ANIMATION_CSS.contains("@keyframes cx-reveal-x"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("@keyframes cx-reveal-bar-x"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("@keyframes cx-reveal-bar-y"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("@keyframes cx-reveal-radar"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("@keyframes cx-reveal-sweep"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("cx-reveal-sweep 1500ms linear"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("11.83%"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("23.50%"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("36.22%"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("58.54%"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("[data-chart-marks-layer]"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("prefers-reduced-motion: reduce"));

    #[component]
    fn AreaAndRadarDefaultsApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 180.0),
            ChartDatum::new("Feb").with_value("desktop", 240.0),
            ChartDatum::new("Mar").with_value("desktop", 210.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            div {
                AreaChart {
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    id: "t35-area",
                    initial_dimension: Some((400.0, 220.0)),
                }
                BarChart {
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    id: "t35-bar-no-anim",
                    initial_dimension: Some((400.0, 220.0)),
                    animate: false,
                }
                RadarChart {
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    id: "t35-radar",
                    initial_dimension: Some((260.0, 260.0)),
                }
                PieChart {
                    data,
                    config: Some(cfg),
                    id: "t35-pie",
                    initial_dimension: Some((260.0, 260.0)),
                    value_key: "desktop",
                }
            }
        }
    }

    let html = render_settled(AreaAndRadarDefaultsApp);
    assert!(html.contains(r#"data-chart-marks-layer="""#));
    assert!(html.contains(r#"data-chart-marks-svg="""#));
    assert!(html.contains(r#"data-chart-entry="reveal-x""#));
    assert!(html.contains(r#"data-chart-entry="reveal-bar-y""#));
    assert!(html.contains(r#"data-chart-entry="reveal-radar""#));
    assert!(html.contains(r#"data-chart-entry="reveal-pie""#));
    assert!(html.contains(r#"data-chart-animate="true""#));
    assert!(html.contains(r#"data-chart-animate="false""#));
    // Grid default stroke_opacity = 0.5
    assert!(html.contains(r#"stroke-opacity="0.5""#));
    // AreaChart default stroke_width = 1.0
    assert!(html.contains(r#"stroke-width="1""#));
    // RadarChart default stroke_width = 0.0 -> stroke="none"
    assert!(
        html.contains(r#"class="cx-radar-polygon""#)
            && html.contains(r#"stroke="none""#),
        "RadarChart default polygon must emit stroke=\"none\""
    );

    // Verify AreaChart X-axis uses PointScale: first tick ("Jan") aligns to plot_x (48.00).
    let has_point_jan = html
        .split("<text ")
        .any(|seg| seg.contains("data-chart-axis-label") && seg.contains(r#"x="48.00""#) && seg.contains(">Jan</text>"));
    assert!(
        has_point_jan,
        "AreaChart X-axis must use PointScale so Jan aligns at plot_x=48.00; got:\n{html}"
    );

    // LineChart active-dot deduplication:
    // Case A: show_dots=true -> exactly 1 active dot (owned by Points), 0 halo rings.
    #[component]
    fn LineDotsOwnedApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            LineChart {
                data,
                config: Some(cfg),
                id: "t35-line-dots",
                initial_dimension: Some((360.0, 200.0)),
                show_dots: true,
                above_marks: rsx! { ActivateDatum { index: 0 } },
            }
        }
    }

    let line_dots_html = render_settled(LineDotsOwnedApp);
    assert_eq!(
        line_dots_html.matches("data-chart-active-dot=").count(),
        1,
        "LineChart with show_dots=true must emit exactly 1 active dot (no Spline+Points duplication)"
    );
    assert_eq!(
        line_dots_html.matches("data-chart-active-halo-ring=").count(),
        0,
        "LineChart default must not emit outer halo ring"
    );

    // Case B: show_dots=false, show_labels=true -> Spline still emits 1 active dot.
    #[component]
    fn LineLabelsOnlyApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            LineChart {
                data,
                config: Some(cfg),
                id: "t35-line-labels",
                initial_dimension: Some((360.0, 200.0)),
                show_dots: false,
                show_labels: true,
                above_marks: rsx! { ActivateDatum { index: 1 } },
            }
        }
    }

    let line_labels_html = render_settled(LineLabelsOnlyApp);
    assert_eq!(
        line_labels_html.matches("data-chart-active-dot=").count(),
        1,
        "LineChart with show_dots=false and show_labels=true must still emit 1 active dot via Spline"
    );
    assert_eq!(line_labels_html.matches("data-chart-point-label=").count(), 2);
}

#[test]
fn track3_6_edge_to_edge_min_tick_gap_and_ssr_immediate_svg() {
    // 1. 91-day interactive AreaChart at 980px with min_tick_gap = 32.0 -> 13 non-overlapping ticks.
    #[component]
    fn NinetyOneDayAreaApp() -> Element {
        let data: Vec<ChartDatum> = (0..91)
            .map(|i| {
                let month = match i / 30 {
                    0 => "Apr",
                    1 => "May",
                    _ => "Jun",
                };
                let day = (i % 30) + 1;
                ChartDatum::new(format!("{month} {day:02}")).with_value("desktop", 100.0 + i as f64)
            })
            .collect();
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            AreaChart {
                data,
                config: Some(cfg),
                id: "t36-91d",
                initial_dimension: Some((980.0, 250.0)),
                show_y_axis: false,
                min_tick_gap: 32.0,
            }
        }
    }

    let html_91d = render_settled(NinetyOneDayAreaApp);
    assert!(
        html_91d.contains("<svg"),
        "headless dioxus-ssr must render <svg> immediately without deferring"
    );
    let tick_count_91d = html_91d.matches("data-chart-axis-label=").count();
    assert!(
        (11..=13).contains(&tick_count_91d),
        "91-day chart at 980px with min_tick_gap=32.0 must emit 11..=13 non-overlapping ticks, got {tick_count_91d}"
    );

    // 2. 6-month AreaChart at 260px with default min_tick_gap (5.0) -> all 6 months visible.
    #[component]
    fn SixMonthAreaApp() -> Element {
        let months = ["January", "February", "March", "April", "May", "June"];
        let data: Vec<ChartDatum> = months
            .iter()
            .enumerate()
            .map(|(i, m)| ChartDatum::new(*m).with_value("desktop", 120.0 + (i as f64) * 30.0))
            .collect();
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            AreaChart {
                data,
                config: Some(cfg),
                id: "t36-6m",
                initial_dimension: Some((260.0, 200.0)),
                show_y_axis: false,
                x_category_format: chartoxus::AxisCategoryFormat::Truncate(3),
            }
        }
    }

    let html_6m = render_settled(SixMonthAreaApp);
    let tick_count_6m = html_6m.matches("data-chart-axis-label=").count();
    assert_eq!(
        tick_count_6m, 6,
        "6-month chart at 260px with default min_tick_gap=5.0 must emit all 6 months, got {tick_count_6m}"
    );
}
