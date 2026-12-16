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
                edge_clamp: true,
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
                    edge_clamp: true,
                    above_marks: rsx! { ReversedScaleProbe {} },
                }
                LineChart {
                    data: six_month_data(),
                    config: Some(cfg),
                    id: "line-reversed",
                    initial_dimension: Some((440.0, 240.0)),
                    reversed: true,
                    edge_clamp: true,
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
    assert_eq!(radar_html.matches("data-chart-radar-grid-fill=").count(), 3);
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

    // Verify AreaChart X-axis uses PointScale: first tick ("Jan") aligns to plot_x (60.00).
    let has_point_jan = html
        .split("<text ")
        .any(|seg| seg.contains("data-chart-axis-label") && seg.contains(r#"x="60.00""#) && seg.contains(">Jan</text>"));
    assert!(
        has_point_jan,
        "AreaChart X-axis must use PointScale so Jan aligns at plot_x=60.00; got:\n{html}"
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
        "LineChart with show_dots=false and show_labels=true must still emit 1 active dot via static foreground Points"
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

#[test]
fn track4_slice2_area_exact_ticks_bar_min_padding_radar_radius_axis_and_radial_parity() {
    // 1. AreaChart y_tick_count=Some(3) on stacked max 505 -> exact 3 Y ticks (0, 300, 600) + 3 gridlines.
    #[component]
    fn AreaExactTicksApp() -> Element {
        let data = vec![
            ChartDatum::new("January")
                .with_value("mobile", 80.0)
                .with_value("desktop", 186.0),
            ChartDatum::new("February")
                .with_value("mobile", 200.0)
                .with_value("desktop", 305.0),
            ChartDatum::new("March")
                .with_value("mobile", 120.0)
                .with_value("desktop", 237.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("mobile", "Mobile", "#10b981")
            .with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            AreaChart {
                data,
                config: Some(cfg),
                id: "t4-area-exact",
                initial_dimension: Some((400.0, 220.0)),
                stacked: true,
                show_x_axis: false,
                show_y_axis: true,
                y_tick_count: Some(3),
            }
        }
    }

    let html_area = render_settled(AreaExactTicksApp);
    assert_eq!(
        html_area.matches(r#"data-chart-grid-line="horizontal""#).count(),
        3,
        "AreaChart y_tick_count=Some(3) must emit exactly 3 horizontal gridlines; got: {html_area}"
    );
    assert_eq!(
        html_area.matches("data-chart-axis-label=").count(),
        3,
        "AreaChart y_tick_count=Some(3) must emit exactly 3 Y axis labels; got: {html_area}"
    );
    assert!(
        html_area.contains(">0</text>")
            && html_area.contains(">300</text>")
            && html_area.contains(">600</text>"),
        "AreaChart stacked max 505 with y_tick_count=Some(3) must emit [0, 300, 600]; got: {html_area}"
    );

    // 2. BarChart min_padding survives live set_canvas_size() + label_color applied.
    #[derive(Clone)]
    struct PaddingCapture(std::rc::Rc<std::cell::RefCell<Option<chartcore::Padding>>>);
    impl PartialEq for PaddingCapture {
        fn eq(&self, _: &Self) -> bool {
            true
        }
    }

    #[component]
    fn BarMinPaddingResizeApp(capture: PaddingCapture) -> Element {
        let ds = ChartDataset::from_datums(vec![
            ChartDatum::new("Jan").with_value("visitors", 186.0),
            ChartDatum::new("Feb").with_value("visitors", -207.0),
            ChartDatum::new("Mar").with_value("visitors", 237.0),
        ]);
        let cfg = ChartConfig::new().with_series("visitors", "Visitors", "#3b82f6");
        let mut ctx = provide_chart_context(cfg, ds, Some("t4-bar-neg".to_owned()), (360.0, 200.0));
        let cap = capture.0.clone();
        use_effect(move || {
            ctx.set_canvas_size(520.0, 280.0);
            *cap.borrow_mut() = Some(*ctx.padding.peek());
        });

        rsx! {
            BarChart {
                show_x_axis: false,
                show_y_axis: false,
                show_labels: true,
                label_color: Some("#808080".to_owned()),
            }
        }
    }

    let captured_pad = std::rc::Rc::new(std::cell::RefCell::new(None));
    let mut bar_vdom = VirtualDom::new_with_props(
        BarMinPaddingResizeApp,
        BarMinPaddingResizeAppProps {
            capture: PaddingCapture(captured_pad.clone()),
        },
    );
    bar_vdom.rebuild_in_place();
    bar_vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_bar = dioxus_ssr::render(&bar_vdom);
    let final_pad = captured_pad
        .borrow()
        .expect("BarChart resize effect must capture final padding");
    assert!(
        final_pad.top >= 20.0 && final_pad.bottom >= 22.0,
        "BarChart min_padding must survive set_canvas_size (top>=20, bottom>=22); got: {final_pad:?}"
    );
    assert!(
        html_bar.contains(r#"data-chart-bar-label="""#)
            && html_bar.contains(r#"style="color: #808080;""#),
        "BarChart label_color must apply to outer bar labels; got: {html_bar}"
    );

    // 3. RadarChart show_radius_axis=true on max 305 scales peak to 305/320 and renders 0,80,160,240,320 ONCE in static_overlay AFTER RadarSeries.
    #[component]
    fn RadarRadiusOverlayApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 305.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
            ChartDatum::new("Mar").with_value("desktop", 180.0),
            ChartDatum::new("Apr").with_value("desktop", 240.0),
            ChartDatum::new("May").with_value("desktop", 160.0),
            ChartDatum::new("Jun").with_value("desktop", 220.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            RadarChart {
                data,
                config: Some(cfg),
                id: "t4-radar-radius",
                initial_dimension: Some((260.0, 260.0)),
                grid_levels: 4,
                show_radius_axis: true,
                radius_axis_angle_deg: Some(30.0),
                radius_axis_color: Some("var(--foreground)".to_owned()),
                show_dots: true,
                dot_radius: 4.0,
            }
        }
    }

    let html_radar = render_settled(RadarRadiusOverlayApp);
    // Max radius = 0.80 * ((260 - 10) * 0.5) = 100.0; cy = 130.0; spoke 0 is at 12 o'clock (angle 0).
    // Peak value 305 scaled against nice_max 320 -> y = 130 - 100 * (305 / 320) = 34.6875 -> 34.69
    let expected_peak_y = 130.0 - 100.0 * (305.0 / 320.0);
    let expected_cy_attr = format!(r#"cy="{expected_peak_y:.2}""#);
    assert!(
        html_radar.contains(&expected_cy_attr),
        "RadarChart peak vertex must scale to 305/320 of max_radius ({expected_cy_attr}); got: {html_radar}"
    );
    assert_eq!(
        html_radar.matches(r#"data-chart-radar-radius-tick="""#).count(),
        5,
        "RadarChart must emit exactly 5 radius ticks (0, 80, 160, 240, 320) once; got: {html_radar}"
    );
    for tick in ["0", "80", "160", "240", "320"] {
        assert!(
            html_radar.contains(&format!(">{tick}</text>")),
            "RadarChart missing radius tick {tick}; got: {html_radar}"
        );
    }
    let marks_svg_pos = html_radar
        .find("data-chart-marks-svg")
        .expect("expected data-chart-marks-svg");
    let polygon_pos = html_radar
        .find("data-chart-radar-polygon=")
        .expect("expected data-chart-radar-polygon");
    let static_svg_pos = html_radar
        .find("data-chart-static-svg")
        .expect("expected data-chart-static-svg");
    let first_tick_pos = html_radar
        .find("data-chart-radar-radius-tick=")
        .expect("expected data-chart-radar-radius-tick");
    assert!(
        marks_svg_pos < polygon_pos
            && polygon_pos < static_svg_pos
            && static_svg_pos < first_tick_pos,
        "Radar radius ticks must render inside static_overlay <svg> AFTER RadarSeries polygons (marks={marks_svg_pos}, poly={polygon_pos}, static={static_svg_pos}, tick={first_tick_pos})"
    );

    // 4. RadialChart: full_track=true partial gauge + stacked single-row multi-series + grid spokes.
    #[component]
    fn RadialParityApp() -> Element {
        let gauge_data = vec![ChartDatum::new("safari").with_value("visitors", 200.0)];
        let gauge_cfg = ChartConfig::new().with_series("safari", "Safari", "#10b981");

        let stacked_data = vec![
            ChartDatum::new("january")
                .with_value("mobile", 570.0)
                .with_value("desktop", 1260.0),
        ];
        let stacked_cfg = ChartConfig::new()
            .with_series("mobile", "Mobile", "#10b981")
            .with_series("desktop", "Desktop", "#3b82f6");

        rsx! {
            div {
                RadialChart {
                    standalone: true,
                    data: gauge_data,
                    config: Some(gauge_cfg),
                    id: "t4-radial-full-track",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    inner_radius: 80.0,
                    outer_radius: 90.0,
                    start_angle: 90.0,
                    end_angle: -160.0,
                    full_track: true,
                    show_grid: true,
                    grid_spoke_count: Some(4),
                }
                RadialChart {
                    standalone: true,
                    data: stacked_data,
                    config: Some(stacked_cfg),
                    series: vec!["mobile".to_owned(), "desktop".to_owned()],
                    id: "t4-radial-stacked",
                    initial_dimension: Some((250.0, 250.0)),
                    inner_radius: 80.0,
                    outer_radius: 110.0,
                    start_angle: 90.0,
                    end_angle: -90.0,
                    stacked: true,
                    corner_radius: Some(5.0),
                }
            }
        }
    }

    let html_radial = render_settled(RadialParityApp);
    // Full 360-degree track on partial gauge emits at least 2 arc commands (full-circle split) in data-chart-arc-track.
    let track_tag = html_radial
        .split("<path ")
        .filter_map(|seg| seg.split('>').next())
        .find(|tag| tag.contains(r#"data-chart-arc-track="""#))
        .expect("expected data-chart-arc-track path");
    assert!(
        track_tag.matches('A').count() >= 4,
        "full_track=true must emit a full 360-degree ring track (outer+inner split arcs); got: {track_tag}"
    );
    // PolarGrid radial spokes emitted when show_grid=true.
    assert_eq!(
        html_radial.matches(r#"data-chart-radial-grid-spoke="""#).count(),
        4,
        "RadialChart show_grid=true must emit 4 default radial grid spokes; got: {html_radial}"
    );
    // Stacked single-row multi-series renders 2 distinct series-colored arcs and 1 deduplicated keyboard target.
    let stacked_section = html_radial
        .split(r#"data-chart="t4-radial-stacked""#)
        .nth(1)
        .expect("expected t4-radial-stacked section");
    assert_eq!(
        stacked_section.matches(r#"data-chart-arc="""#).count(),
        2,
        "stacked single-row multi-series RadialChart must emit 2 <Arc> paths; got: {stacked_section}"
    );
    assert!(
        stacked_section.contains("var(--color-mobile")
            && stacked_section.contains("var(--color-desktop"),
        "stacked multi-series RadialChart must resolve distinct series colors (mobile & desktop); got: {stacked_section}"
    );
    assert_eq!(
        stacked_section.matches("data-chart-hit-target=").count(),
        1,
        "stacked single-row RadialChart must deduplicate keyboard hit targets to 1 row; got: {stacked_section}"
    );
}

fn parse_attr_f64(tag: &str, name: &str) -> f64 {
    let needle = format!(r#"{name}=""#);
    let rest = tag
        .split(&needle)
        .nth(1)
        .unwrap_or_else(|| panic!("missing attr {name} in tag: {tag}"));
    let val = rest
        .split('"')
        .next()
        .unwrap_or_else(|| panic!("unterminated attr {name} in tag: {tag}"));
    val.parse::<f64>()
        .unwrap_or_else(|e| panic!("invalid f64 for {name}={val:?}: {e}"))
}

#[test]
fn radial_polar_grid_geometry_and_ccw_entry_animation_parity() {
    use chartoxus::CHARTOXUS_ANIMATION_CSS;

    // 1. Verify CSS keyframes and [data-chart-entry] rules in CHARTOXUS_ANIMATION_CSS.
    assert!(CHARTOXUS_ANIMATION_CSS.contains("@keyframes cx-reveal-sweep-ccw {"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("@keyframes cx-reveal-sweep-ccw-bottom {"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains(
        r#"[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-radial-ccw"]"#
    ));
    assert!(CHARTOXUS_ANIMATION_CSS.contains("cx-reveal-sweep-ccw 1500ms linear 0ms backwards;"));
    assert!(CHARTOXUS_ANIMATION_CSS.contains(
        r#"[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-radial-ccw-bottom"]"#
    ));
    assert!(
        CHARTOXUS_ANIMATION_CSS.contains("cx-reveal-sweep-ccw-bottom 1500ms linear 0ms backwards;")
    );

    // 2. 5-browser RadialChart with show_grid=true (90 -> -270, inner=30, outer=100).
    #[component]
    fn RadialGridAndEntryApp() -> Element {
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
            div {
                RadialChart {
                    standalone: true,
                    data: browsers.clone(),
                    config: Some(cfg.clone()),
                    id: "radial-grid-ccw",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    inner_radius: 30.0,
                    outer_radius: 100.0,
                    start_angle: 90.0,
                    end_angle: -270.0,
                    show_grid: true,
                    show_track: false,
                }
                RadialChart {
                    standalone: true,
                    data: browsers.clone(),
                    config: Some(cfg.clone()),
                    id: "radial-ccw-bottom",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    inner_radius: 30.0,
                    outer_radius: 110.0,
                    start_angle: 180.0,
                    end_angle: -290.0,
                }
                RadialChart {
                    standalone: true,
                    data: browsers.clone(),
                    config: Some(cfg.clone()),
                    id: "radial-cw-full",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    start_angle: 0.0,
                    end_angle: 360.0,
                }
                RadialChart {
                    standalone: true,
                    data: browsers,
                    config: Some(cfg),
                    id: "radial-cw-semi",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    start_angle: -90.0,
                    end_angle: 90.0,
                }
            }
        }
    }

    let html = render_settled(RadialGridAndEntryApp);
    let grid_section = html
        .split(r#"data-chart="radial-grid-ccw""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="radial-ccw-bottom""#).next())
        .expect("expected radial-grid-ccw section");

    // Exactly 5 concentric band-center <circle> rings (one per browser bar).
    assert_eq!(
        grid_section.matches(r#"data-chart-radial-grid-ring="""#).count(),
        5,
        "5-browser RadialChart must emit exactly 5 band-center concentric circles; got: {grid_section}"
    );

    // Exactly 14 angle-axis tick spokes for [0, 275] via chartcore::ticks(0, 275, 10).
    let spoke_tags: Vec<&str> = grid_section
        .split("<line ")
        .filter_map(|seg| seg.split('>').next())
        .filter(|tag| tag.contains(r#"data-chart-radial-grid-spoke="""#))
        .collect();
    assert_eq!(
        spoke_tags.len(),
        14,
        "5-browser RadialChart [0, 275] must emit 14 radial grid spokes; got {}",
        spoke_tags.len()
    );

    // Every spoke starts at r = inner_radius (30.0), NOT at center (cx, cy), and ends at outer_radius (100.0).
    let (cx, cy) = (125.0_f64, 125.0_f64);
    for tag in &spoke_tags {
        let x1 = parse_attr_f64(tag, "x1");
        let y1 = parse_attr_f64(tag, "y1");
        let x2 = parse_attr_f64(tag, "x2");
        let y2 = parse_attr_f64(tag, "y2");
        let r1 = (x1 - cx).hypot(y1 - cy);
        let r2 = (x2 - cx).hypot(y2 - cy);
        assert!(
            (r1 - 30.0).abs() < 0.05,
            "expected spoke start radius == 30.0 (not 0.0), got r1={r1:.3} in {tag}"
        );
        assert!(
            (r2 - 100.0).abs() < 0.05,
            "expected spoke end radius == 100.0, got r2={r2:.3} in {tag}"
        );
    }

    // Automatic entry animations by start_angle / sweep direction.
    assert!(
        grid_section.contains(r#"data-chart-entry="reveal-radial-ccw""#),
        "90 -> -270 RadialChart must emit data-chart-entry=\"reveal-radial-ccw\""
    );

    let bottom_section = html
        .split(r#"data-chart="radial-ccw-bottom""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="radial-cw-full""#).next())
        .expect("expected radial-ccw-bottom section");
    assert!(
        bottom_section.contains(r#"data-chart-entry="reveal-radial-ccw-bottom""#),
        "180 -> -290 RadialChart must emit data-chart-entry=\"reveal-radial-ccw-bottom\""
    );

    let cw_full_section = html
        .split(r#"data-chart="radial-cw-full""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="radial-cw-semi""#).next())
        .expect("expected radial-cw-full section");
    assert!(
        cw_full_section.contains(r#"data-chart-entry="reveal-radial""#),
        "0 -> 360 CW RadialChart must preserve data-chart-entry=\"reveal-radial\""
    );

    let cw_semi_section = html
        .split(r#"data-chart="radial-cw-semi""#)
        .nth(1)
        .expect("expected radial-cw-semi section");
    assert!(
        cw_semi_section.contains(r#"data-chart-entry="reveal-radial""#),
        "-90 -> 90 CW RadialChart must preserve data-chart-entry=\"reveal-radial\""
    );
}

#[test]
fn track4_5_cartesian_and_polar_parity_regressions() {
    use chartcore::StackMode;
    use chartoxus::{CHARTOXUS_ANIMATION_CSS, CenterLabel, PieLabelPosition, TooltipAnchor};

    // 1. CHARTOXUS_ANIMATION_CSS includes reveal-pie-ccw rule.
    assert!(
        CHARTOXUS_ANIMATION_CSS.contains(
            r#"[data-chart-marks-layer][data-chart-animate="true"][data-chart-entry="reveal-pie-ccw"]"#
        ),
        "CHARTOXUS_ANIMATION_CSS must define reveal-pie-ccw selector"
    );
    assert!(
        CHARTOXUS_ANIMATION_CSS.contains("cx-reveal-sweep-ccw 1500ms linear 400ms backwards"),
        "reveal-pie-ccw must animate with cx-reveal-sweep-ccw 1500ms linear 400ms backwards"
    );

    // 2. PieChart CCW animation, label_line_length != label_offset, outer_radius <= 0 auto-size,
    //    and CenterLabel dominant_baseline.
    #[component]
    fn PieAndCenterLabelApp() -> Element {
        let data = vec![
            ChartDatum::new("Chrome").with_value("visitors", 275.0),
            ChartDatum::new("Safari").with_value("visitors", 200.0),
            ChartDatum::new("Firefox").with_value("visitors", 187.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("chrome", "Chrome", "#2563eb")
            .with_series("safari", "Safari", "#60a5fa")
            .with_series("firefox", "Firefox", "#93c5fd");
        rsx! {
            div {
                PieChart {
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    id: "t45-pie-ccw",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    outer_radius: 0.0,
                    start_angle: 90.0,
                    end_angle: -270.0,
                    show_labels: true,
                    label_position: PieLabelPosition::Outside,
                    label_line_length: Some(20.0),
                    label_offset: Some(28.0),
                    show_label_line: true,
                    above_marks: rsx! {
                        CenterLabel {
                            title: "662",
                            subtitle: "Visitors",
                            dominant_baseline: "alphabetic",
                        }
                    },
                }
                PieChart {
                    data,
                    config: Some(cfg),
                    id: "t45-pie-cw",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    outer_radius: 96.0,
                    start_angle: 0.0,
                    end_angle: 360.0,
                    above_marks: rsx! {
                        CenterLabel {
                            title: "662",
                            subtitle: "Default",
                        }
                    },
                }
            }
        }
    }

    let pie_html = render_settled(PieAndCenterLabelApp);
    let ccw_part = pie_html
        .split(r#"data-chart="t45-pie-ccw""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="t45-pie-cw""#).next())
        .expect("t45-pie-ccw section");
    assert!(
        ccw_part.contains(r#"data-chart-entry="reveal-pie-ccw""#),
        "90 -> -270 PieChart must emit reveal-pie-ccw"
    );
    // outer_radius <= 0 auto-sizes to 0.80 * ((250 - 10) * 0.5) = 96.00.
    assert!(
        ccw_part.contains(r#"data-outer-radius="96.00""#),
        "outer_radius <= 0 must auto-size to 96.00 at 250x250; got:\n{ccw_part}"
    );
    // Verify connector line length (20px) is strictly shorter than label offset (28px).
    let line_tag = ccw_part
        .split("<line ")
        .filter_map(|seg| seg.split('>').next())
        .find(|tag| tag.contains(r#"data-chart-pie-label-line="""#))
        .expect("expected pie label line");
    let label_tag = ccw_part
        .split("<text ")
        .filter_map(|seg| seg.split('>').next())
        .find(|tag| tag.contains(r#"data-chart-pie-label="""#))
        .expect("expected pie label text");
    let line_r2 = (parse_attr_f64(line_tag, " x2") - 125.0)
        .hypot(parse_attr_f64(line_tag, " y2") - 125.0);
    let label_r = (parse_attr_f64(label_tag, " x") - 125.0)
        .hypot(parse_attr_f64(label_tag, " y") - 125.0);
    assert!(
        (line_r2 - 116.0).abs() < 0.2,
        "connector line end radius must be 96 + 20 = 116, got {line_r2:.2}"
    );
    assert!(
        (label_r - 124.0).abs() < 0.2,
        "label text radius must be 96 + 28 = 124, got {label_r:.2}"
    );
    assert!(
        ccw_part.contains(r#"dominant-baseline="alphabetic""#),
        "CenterLabel must forward dominant_baseline=\"alphabetic\""
    );

    let cw_part = pie_html
        .split(r#"data-chart="t45-pie-cw""#)
        .nth(1)
        .expect("t45-pie-cw section");
    assert!(
        cw_part.contains(r#"data-chart-entry="reveal-pie""#),
        "0 -> 360 PieChart must emit reveal-pie"
    );
    assert!(
        cw_part.contains(r#"dominant-baseline="central""#),
        "CenterLabel default dominant_baseline must remain central"
    );

    // 3. RadarGrid concentric ring fills + composed fill-opacity and stroke-opacity (no <g opacity>).
    #[component]
    fn RadarConcentricFillApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 186.0),
            ChartDatum::new("Feb").with_value("desktop", 305.0),
            ChartDatum::new("Mar").with_value("desktop", 237.0),
            ChartDatum::new("Apr").with_value("desktop", 73.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#2563eb");
        rsx! {
            RadarChart {
                data,
                config: Some(cfg),
                id: "t45-radar-fill",
                initial_dimension: Some((250.0, 250.0)),
                grid_levels: 4,
                grid_fill: Some("#2563eb".to_owned()),
                grid_fill_opacity: Some(0.4),
                grid_stroke_opacity: Some(0.5),
                grid_opacity: Some(0.5),
            }
        }
    }

    let radar_html = render_settled(RadarConcentricFillApp);
    assert_eq!(
        radar_html.matches(r#"data-chart-radar-grid-fill="""#).count(),
        4,
        "RadarGrid must emit one filled path per ring (4 levels); got:\n{radar_html}"
    );
    assert!(
        !radar_html.contains(r#"<g opacity="#),
        "RadarGrid must not wrap filled rings in a flattening <g opacity=...>; got:\n{radar_html}"
    );
    // Composed fill-opacity = 0.4 * 0.5 = 0.2; composed stroke-opacity = 0.5 * 0.5 = 0.25.
    assert!(
        radar_html.contains(r#"fill-opacity="0.2""#),
        "RadarGrid ring fill must compose grid_fill_opacity * grid_opacity = 0.2; got:\n{radar_html}"
    );
    assert!(
        radar_html.contains(r#"stroke-opacity="0.25""#),
        "RadarGrid rings and spokes must compose grid_stroke_opacity * grid_opacity = 0.25; got:\n{radar_html}"
    );

    // 4. BarChart: bar midpoint tooltip anchor (vertical stacked + horizontal),
    //    label_inherit_bar_color, edge_clamp=false default, preserve_end, and StackMode::Expand 5 ticks.
    #[component]
    fn BarAnchorProbe() -> Element {
        let ctx = use_chart();
        let anchors = ctx.datum_anchors.read();
        let a0 = anchors.first().and_then(|a| *a);
        let (ax, ay) = a0.map_or((0.0, 0.0), |a| (a.x, a.y));
        rsx! {
            g {
                "data-probe-anchor-x": "{ax:.2}",
                "data-probe-anchor-y": "{ay:.2}",
            }
        }
    }

    #[component]
    fn BarMidpointAndColorApp() -> Element {
        let stacked_data = vec![
            ChartDatum::new("Mon")
                .with_value("running", 450.0)
                .with_value("swimming", 300.0),
            ChartDatum::new("Tue")
                .with_value("running", 380.0)
                .with_value("swimming", 420.0),
        ];
        let stacked_cfg = ChartConfig::new()
            .with_series("running", "Running", "#2563eb")
            .with_series("swimming", "Swimming", "#60a5fa");

        let neg_data = vec![
            ChartDatum::new("Jan")
                .with_value("visitors", 186.0)
                .with_color("#16a34a"),
            ChartDatum::new("Feb")
                .with_value("visitors", -209.0)
                .with_color("#dc2626"),
        ];
        let neg_cfg = ChartConfig::new().with_series("visitors", "Visitors", "#2563eb");

        let dense_data: Vec<ChartDatum> = (1..=30)
            .map(|d| ChartDatum::new(format!("Apr {d}")).with_value("desktop", (d * 10) as f64))
            .collect();
        let dense_cfg = ChartConfig::new().with_series("desktop", "Desktop", "#2563eb");

        rsx! {
            div {
                BarChart {
                    data: stacked_data.clone(),
                    config: Some(stacked_cfg.clone()),
                    id: "t45-bar-stacked",
                    initial_dimension: Some((400.0, 200.0)),
                    padding: Some(chartcore::Padding::new(0.0, 0.0, 0.0, 0.0)),
                    stacked: true,
                    show_x_axis: true,
                    show_y_axis: false,
                    above_marks: rsx! { BarAnchorProbe {} },
                    tooltip: Some(rsx! { div { "tip" } }),
                }
                BarChart {
                    data: neg_data,
                    config: Some(neg_cfg),
                    id: "t45-bar-neg",
                    initial_dimension: Some((360.0, 200.0)),
                    show_labels: true,
                    label_inherit_bar_color: true,
                }
                BarChart {
                    data: dense_data,
                    config: Some(dense_cfg),
                    id: "t45-bar-preserve-end",
                    initial_dimension: Some((300.0, 200.0)),
                    x_tick_preserve_end: true,
                }
                AreaChart {
                    data: stacked_data,
                    config: Some(stacked_cfg),
                    id: "t45-area-expand",
                    initial_dimension: Some((360.0, 200.0)),
                    stack_mode: Some(StackMode::Expand),
                }
                Chart {
                    id: "t45-tooltip-gap-default",
                    initial_dimension: (300.0, 200.0),
                    TooltipAnchor {
                        div { "default-gap" }
                    }
                }
            }
        }
    }

    let bar_html = render_settled(BarMidpointAndColorApp);

    // Stacked bar row 0: running [0..450] mid=225, swimming [450..750] mid=600 -> mean=412.5.
    // Domain max for max=800 with exact_y_ticks(5) is 800.0; plot_y=0..200 -> y = 200 * (1 - 412.5/800) = 96.875 -> 96.88.
    let stacked_part = bar_html
        .split(r#"data-chart="t45-bar-stacked""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="t45-bar-neg""#).next())
        .expect("t45-bar-stacked section");
    assert!(
        stacked_part.contains(r#"data-probe-anchor-y="96.88""#),
        "stacked BarChart row 0 anchor Y must sit at mean of segment midpoints (96.88); got:\n{stacked_part}"
    );
    // Default edge_clamp=false -> X ticks are centered with text-anchor="middle".
    assert!(
        stacked_part.contains(r#"text-anchor="middle" dominant-baseline="auto">Mon</text>"#),
        "BarChart default edge_clamp=false must keep first tick centered; got:\n{stacked_part}"
    );

    // label_inherit_bar_color=true -> bar labels inherit each bar's resolved color.
    let neg_part = bar_html
        .split(r#"data-chart="t45-bar-neg""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="t45-bar-preserve-end""#).next())
        .expect("t45-bar-neg section");
    assert!(
        neg_part.contains(r#"class="cx-bar-label""#)
            && neg_part.contains(r#"style="color: #16a34a;""#)
            && neg_part.contains(r#"style="color: #dc2626;""#),
        "label_inherit_bar_color=true must apply per-bar color via style=\"color: ...;\" + fill=\"currentColor\"; got:\n{neg_part}"
    );

    // x_tick_preserve_end=true -> last tick ("Apr 30") is guaranteed visible.
    let preserve_part = bar_html
        .split(r#"data-chart="t45-bar-preserve-end""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="t45-area-expand""#).next())
        .expect("t45-bar-preserve-end section");
    assert!(
        preserve_part.contains(">Apr 30</text>"),
        "x_tick_preserve_end=true must preserve the last X tick (Apr 30); got:\n{preserve_part}"
    );

    // StackMode::Expand with exact_y_ticks=true -> exactly 5 horizontal gridlines [0, 0.25, 0.5, 0.75, 1.0].
    let expand_part = bar_html
        .split(r#"data-chart="t45-area-expand""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="t45-tooltip-gap-default""#).next())
        .expect("t45-area-expand section");
    assert_eq!(
        expand_part.matches(r#"data-chart-grid-line="horizontal""#).count(),
        5,
        "AreaChart StackMode::Expand must emit exactly 5 horizontal gridlines; got:\n{expand_part}"
    );
}

#[test]
fn track_b_m01_radial_tracks_in_static_base_and_stacked_arc_count() {
    #[component]
    fn RadialTracksApp() -> Element {
        let gauge_data = vec![ChartDatum::new("safari").with_value("visitors", 200.0)];
        let gauge_cfg = ChartConfig::new().with_series("safari", "Safari", "#10b981");

        let stacked_data = vec![
            ChartDatum::new("january")
                .with_value("mobile", 570.0)
                .with_value("desktop", 1260.0),
        ];
        let stacked_cfg = ChartConfig::new()
            .with_series("mobile", "Mobile", "#10b981")
            .with_series("desktop", "Desktop", "#3b82f6");

        rsx! {
            div {
                RadialChart {
                    standalone: true,
                    data: gauge_data,
                    config: Some(gauge_cfg),
                    id: "tb-m01-gauge",
                    initial_dimension: Some((250.0, 250.0)),
                    value_key: "visitors",
                    max_value: Some(250.0),
                    start_angle: 90.0,
                    end_angle: -160.0,
                    show_track: true,
                    full_track: true,
                }
                RadialChart {
                    standalone: true,
                    data: stacked_data,
                    config: Some(stacked_cfg),
                    id: "tb-m01-stacked",
                    initial_dimension: Some((250.0, 250.0)),
                    series: vec!["mobile".to_owned(), "desktop".to_owned()],
                    stacked: true,
                    show_track: true,
                    start_angle: 90.0,
                    end_angle: -90.0,
                }
            }
        }
    }

    let html = render_settled(RadialTracksApp);
    let gauge = html
        .split(r#"data-chart="tb-m01-gauge""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m01-stacked""#).next())
        .expect("tb-m01-gauge section");
    let marks_pos = gauge
        .find("data-chart-marks-layer")
        .expect("marks layer in gauge");
    let track_pos = gauge
        .find("data-chart-arc-track=")
        .expect("arc track in gauge");
    assert!(
        track_pos < marks_pos,
        "M-01: track must render in static base SVG before data-chart-marks-layer (track={track_pos}, marks={marks_pos})"
    );
    assert_eq!(
        gauge[marks_pos..].matches("data-chart-arc-track=").count(),
        0,
        "M-01: zero tracks allowed inside data-chart-marks-layer"
    );

    let stacked = html
        .split(r#"data-chart="tb-m01-stacked""#)
        .nth(1)
        .expect("tb-m01-stacked section");
    let stacked_marks_pos = stacked
        .find("data-chart-marks-layer")
        .expect("marks layer in stacked radial");
    assert_eq!(
        stacked[..stacked_marks_pos]
            .matches("data-chart-arc-track=")
            .count(),
        1,
        "M-01: stacked radial emits 1 deduplicated track in static base"
    );
    assert_eq!(
        stacked[stacked_marks_pos..]
            .matches("data-chart-arc-track=")
            .count(),
        0,
        "M-01: zero tracks inside stacked radial marks layer"
    );
    assert_eq!(
        stacked.matches(r#"data-chart-arc="""#).count(),
        2,
        "M-01: 2-segment stacked radial must preserve data-chart-arc count == 2"
    );
}

#[test]
fn track_b_m02_radar_radius_axis_in_static_foreground() {
    #[component]
    fn RadarStaticRadiusApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 260.0),
            ChartDatum::new("Feb").with_value("desktop", 180.0),
            ChartDatum::new("Mar").with_value("desktop", 210.0),
            ChartDatum::new("Apr").with_value("desktop", 150.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            RadarChart {
                data,
                config: Some(cfg),
                id: "tb-m02-radar",
                initial_dimension: Some((260.0, 260.0)),
                show_radius_axis: true,
            }
        }
    }

    let html = render_settled(RadarStaticRadiusApp);
    let marks_pos = html
        .find("data-chart-marks-layer")
        .expect("marks layer in radar");
    let static_pos = html
        .find("data-chart-static-layer")
        .expect("static foreground layer in radar");
    let tick_pos = html
        .find("data-chart-radar-radius-tick=")
        .expect("radius tick in radar");
    assert!(
        marks_pos < static_pos && static_pos < tick_pos,
        "M-02: radius ticks must appear inside data-chart-static-layer after data-chart-marks-layer"
    );
    let static_tag_end = html[static_pos..]
        .find('>')
        .map(|o| static_pos + o)
        .expect("closing > for static layer");
    let static_open_tag = &html[static_pos..static_tag_end];
    assert!(
        !static_open_tag.contains("data-chart-entry")
            && !static_open_tag.contains("data-chart-animate"),
        "M-02: static foreground layer must have zero data-chart-entry / data-chart-animate; got: {static_open_tag}"
    );
}

#[test]
fn track_b_m03_all_six_shells_above_marks_static_and_idle_omitted() {
    #[component]
    fn SixShellsAboveMarksApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 120.0),
            ChartDatum::new("Feb").with_value("desktop", 240.0),
            ChartDatum::new("Mar").with_value("desktop", 180.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            div {
                // With above_marks across all 6 shells
                AreaChart {
                    standalone: true,
                    id: "tb-m03-area-above",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    above_marks: rsx! { text { "data-tb-above": "area", "A" } },
                }
                BarChart {
                    standalone: true,
                    id: "tb-m03-bar-above",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    above_marks: rsx! { text { "data-tb-above": "bar", "B" } },
                }
                LineChart {
                    standalone: true,
                    id: "tb-m03-line-above",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    show_dots: false,
                    above_marks: rsx! { text { "data-tb-above": "line", "L" } },
                }
                PieChart {
                    standalone: true,
                    id: "tb-m03-pie-above",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    show_labels: false,
                    above_marks: rsx! { CenterLabel { title: "540", subtitle: "Total" } },
                }
                RadarChart {
                    standalone: true,
                    id: "tb-m03-radar-above",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    above_marks: rsx! { text { "data-tb-above": "radar", "R" } },
                }
                RadialChart {
                    standalone: true,
                    id: "tb-m03-radial-above",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    above_marks: rsx! { CenterLabel { title: "240", subtitle: "Max" } },
                }
                // Idle charts with empty above_marks and no static foreground marks
                AreaChart {
                    standalone: true,
                    id: "tb-m03-area-idle",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                }
                BarChart {
                    standalone: true,
                    id: "tb-m03-bar-idle",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                }
                LineChart {
                    standalone: true,
                    id: "tb-m03-line-idle",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    show_dots: false,
                }
                PieChart {
                    standalone: true,
                    id: "tb-m03-pie-idle",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    show_labels: false,
                }
                RadarChart {
                    standalone: true,
                    id: "tb-m03-radar-idle",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                }
                RadialChart {
                    standalone: true,
                    id: "tb-m03-radial-idle",
                    data,
                    config: Some(cfg),
                }
            }
        }
    }

    let html = render_settled(SixShellsAboveMarksApp);
    let sections = [
        ("tb-m03-area-above", "tb-m03-bar-above", r#"data-tb-above="area""#),
        ("tb-m03-bar-above", "tb-m03-line-above", r#"data-tb-above="bar""#),
        ("tb-m03-line-above", "tb-m03-pie-above", r#"data-tb-above="line""#),
        ("tb-m03-pie-above", "tb-m03-radar-above", r#"data-chart-center-label="""#),
        ("tb-m03-radar-above", "tb-m03-radial-above", r#"data-tb-above="radar""#),
        ("tb-m03-radial-above", "tb-m03-area-idle", r#"data-chart-center-label="""#),
    ];
    for (id, next_id, marker) in sections {
        let part = html
            .split(&format!(r#"data-chart="{id}""#))
            .nth(1)
            .and_then(|s| s.split(&format!(r#"data-chart="{next_id}""#)).next())
            .unwrap_or_else(|| panic!("missing section {id}"));
        let marks_pos = part.find("data-chart-marks-layer").expect("marks layer");
        let static_pos = part.find("data-chart-static-layer").expect("static layer");
        let marker_pos = part.find(marker).unwrap_or_else(|| panic!("missing {marker} in {id}"));
        assert!(
            marks_pos < static_pos && static_pos < marker_pos,
            "M-03 ({id}): above_marks must render inside data-chart-static-layer after marks layer"
        );
    }

    let idle_ids = [
        ("tb-m03-area-idle", Some("tb-m03-bar-idle")),
        ("tb-m03-bar-idle", Some("tb-m03-line-idle")),
        ("tb-m03-line-idle", Some("tb-m03-pie-idle")),
        ("tb-m03-pie-idle", Some("tb-m03-radar-idle")),
        ("tb-m03-radar-idle", Some("tb-m03-radial-idle")),
        ("tb-m03-radial-idle", None),
    ];
    for (id, next_opt) in idle_ids {
        let tail = html
            .split(&format!(r#"data-chart="{id}""#))
            .nth(1)
            .unwrap_or_else(|| panic!("missing idle section {id}"));
        let part = match next_opt {
            Some(next_id) => tail
                .split(&format!(r#"data-chart="{next_id}""#))
                .next()
                .unwrap_or(tail),
            None => tail,
        };
        assert!(
            !part.contains("data-chart-static-layer"),
            "M-03 ({id}): idle chart with empty above_marks must omit data-chart-static-layer"
        );
    }
}

#[test]
fn track_b_m04_m08c_line_static_dots_points_active_and_area_active_overlay() {
    #[component]
    fn DotsAndActiveApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 220.0),
            ChartDatum::new("Mar").with_value("desktop", 160.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            div {
                LineChart {
                    standalone: true,
                    id: "tb-m04-line-dots",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    show_dots: true,
                }
                LineChart {
                    standalone: true,
                    id: "tb-m04-line-nodots-active",
                    data,
                    config: Some(cfg),
                    show_dots: false,
                    show_active_dot: true,
                    above_marks: rsx! { ActivateDatum { index: 1 } },
                }
            }
        }
    }

    let html = render_settled(DotsAndActiveApp);

    // 1. LineChart vertex dots live inside data-chart-static-layer, not marks_overlay.
    let line_dots = html
        .split(r#"data-chart="tb-m04-line-dots""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m04-line-nodots-active""#).next())
        .expect("tb-m04-line-dots section");
    let marks_pos = line_dots.find("data-chart-marks-layer").expect("marks layer");
    let static_pos = line_dots
        .find("data-chart-static-layer")
        .expect("static layer for line dots");
    let point_pos = line_dots
        .find("data-chart-point=")
        .expect("line vertex dot");
    assert!(
        marks_pos < static_pos && static_pos < point_pos,
        "M-04: LineChart vertex dots must render in static foreground layer"
    );
    assert_eq!(
        line_dots[marks_pos..static_pos]
            .matches("data-chart-point=")
            .count(),
        0,
        "M-04: zero vertex dots inside animated marks layer"
    );

    // 2. Points with show_dots=false, show_active_dot=true renders active dot in static foreground.
    let line_nodots = html
        .split(r#"data-chart="tb-m04-line-nodots-active""#)
        .nth(1)
        .expect("tb-m04-line-nodots-active section");
    let static_pos_nd = line_nodots
        .find("data-chart-static-layer")
        .expect("static layer for active dot");
    let active_dot_pos = line_nodots
        .find("data-chart-active-dot=")
        .expect("active dot");
    assert!(
        static_pos_nd < active_dot_pos,
        "M-08c: LineChart active dot must render in static foreground layer"
    );
    assert_eq!(line_nodots.matches("data-chart-active-dot=").count(), 1);
    assert_eq!(line_nodots.matches("data-chart-point=").count(), 0);

    // 3. AreaChart active dot/halo renders in static foreground with data-chart-area-active,
    //    zero duplicate <linearGradient id> and single data-chart-areas="".
    #[component]
    fn AreaActiveOnlyApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 220.0),
            ChartDatum::new("Mar").with_value("desktop", 160.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        rsx! {
            AreaChart {
                standalone: true,
                id: "tb-m08c-area-active-solo",
                data,
                config: Some(cfg),
                gradient: true,
                show_active_dot: true,
                show_active_halo: true,
                above_marks: rsx! { ActivateDatum { index: 1 } },
            }
        }
    }
    let area = render_settled(AreaActiveOnlyApp);
    let area_static_pos = area
        .find("data-chart-static-layer")
        .expect("static layer for area active");
    let area_active_pos = area
        .find(r#"data-chart-area-active="""#)
        .unwrap_or_else(|| panic!("data-chart-area-active in static layer; got:\n{area}"));
    assert!(
        area_static_pos < area_active_pos,
        "M-08c: AreaChart active dot/halo must render in static foreground"
    );
    assert_eq!(
        area.matches("<linearGradient").count(),
        1,
        "M-08c: AreaChart active_dot_only must not emit duplicate <linearGradient>"
    );
    assert_eq!(
        area.matches(r#"data-chart-areas="""#).count(),
        1,
        "M-08c: AreaChart active_dot_only must not emit duplicate data-chart-areas"
    );
    assert_eq!(area.matches("data-chart-active-halo=").count(), 1);
}

#[test]
fn track_b_m05_deferred_data_labels_and_animate_false() {
    use chartoxus::primitives::{BarLabelSource, PieSecondaryRing};

    #[component]
    fn DeferredLabelsApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan")
                .with_value("desktop", 186.0)
                .with_value("mobile", 80.0),
            ChartDatum::new("Feb")
                .with_value("desktop", 305.0)
                .with_value("mobile", 200.0),
        ];
        let cfg = ChartConfig::new()
            .with_series("desktop", "Desktop", "#3b82f6")
            .with_series("mobile", "Mobile", "#10b981");
        rsx! {
            div {
                RadialChart {
                    standalone: true,
                    id: "tb-m05-radial",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    value_key: "desktop",
                    show_labels: true,
                }
                PieChart {
                    standalone: true,
                    id: "tb-m05-pie",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    value_key: "desktop",
                    show_labels: true,
                    secondary_rings: vec![PieSecondaryRing {
                        value_key: "mobile".to_owned(),
                        inner_radius: 20.0,
                        outer_radius: 40.0,
                        ..Default::default()
                    }],
                }
                BarChart {
                    standalone: true,
                    id: "tb-m05-bar",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    series: vec!["desktop".to_owned()],
                    show_labels: true,
                    inside_label_source: Some(BarLabelSource::Category),
                }
                LineChart {
                    standalone: true,
                    id: "tb-m05-line",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    series: vec!["desktop".to_owned()],
                    show_labels: true,
                    animate: false,
                }
            }
        }
    }

    let html = render_settled(DeferredLabelsApp);

    // Radial: deferred reveal-labels-1500
    let radial = html
        .split(r#"data-chart="tb-m05-radial""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m05-pie""#).next())
        .expect("radial section");
    let radial_labels_layer = radial
        .find(r#"data-chart-entry="reveal-labels-1500""#)
        .expect("radial reveal-labels-1500 layer");
    assert_eq!(
        radial[..radial_labels_layer]
            .matches("data-chart-radial-label=")
            .count(),
        0,
        "M-05: radial primary marks layer must contain zero labels"
    );
    assert_eq!(
        radial[radial_labels_layer..]
            .matches("data-chart-radial-label=")
            .count(),
        2
    );

    // Pie: deferred reveal-labels-1900, 2-ring preserves data-chart-pie="" count == 2
    let pie = html
        .split(r#"data-chart="tb-m05-pie""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m05-bar""#).next())
        .expect("pie section");
    let pie_labels_layer = pie
        .find(r#"data-chart-entry="reveal-labels-1900""#)
        .expect("pie reveal-labels-1900 layer");
    assert_eq!(
        pie[..pie_labels_layer]
            .matches("data-chart-pie-label=")
            .count(),
        0,
        "M-05: pie primary marks layer must contain zero labels"
    );
    assert_eq!(
        pie[pie_labels_layer..]
            .matches("data-chart-pie-label=")
            .count(),
        2
    );
    assert_eq!(
        pie.matches(r#"data-chart-pie="""#).count(),
        2,
        "M-05: 2-ring PieChart must preserve data-chart-pie count == 2"
    );

    // Bar: deferred reveal-labels-400 for both outer and inside labels
    let bar = html
        .split(r#"data-chart="tb-m05-bar""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m05-line""#).next())
        .expect("bar section");
    let bar_labels_layer = bar
        .find(r#"data-chart-entry="reveal-labels-400""#)
        .expect("bar reveal-labels-400 layer");
    assert_eq!(
        bar[..bar_labels_layer]
            .matches("data-chart-bar-label=")
            .count(),
        0
    );
    assert_eq!(
        bar[..bar_labels_layer]
            .matches("data-chart-bar-inside-label=")
            .count(),
        0
    );
    assert_eq!(
        bar[bar_labels_layer..]
            .matches("data-chart-bar-label=")
            .count(),
        2
    );
    assert_eq!(
        bar[bar_labels_layer..]
            .matches("data-chart-bar-inside-label=")
            .count(),
        2
    );
    assert_eq!(bar.matches(r#"data-chart-bars="""#).count(), 1);

    // Line: deferred reveal-labels-1500 and animate: false -> data-chart-animate="false"
    let line = html
        .split(r#"data-chart="tb-m05-line""#)
        .nth(1)
        .expect("line section");
    let line_labels_layer = line
        .find(r#"data-chart-entry="reveal-labels-1500""#)
        .expect("line reveal-labels-1500 layer");
    assert_eq!(
        line[..line_labels_layer]
            .matches("data-chart-point-label=")
            .count(),
        0
    );
    assert_eq!(
        line[line_labels_layer..]
            .matches("data-chart-point-label=")
            .count(),
        2
    );
    assert_eq!(
        line.matches(r#"data-chart-animate="false""#).count(),
        2,
        "M-05: animate=false must set data-chart-animate=\"false\" on both marks and deferred label layers"
    );
}

#[test]
fn track_b_m06_radial_partial_sweep_presets_and_seven_vertex_invariant() {
    #[component]
    fn RadialBucketsApp() -> Element {
        let data = vec![ChartDatum::new("safari").with_value("visitors", 200.0)];
        let cfg = ChartConfig::new().with_series("safari", "Safari", "#10b981");
        rsx! {
            div {
                RadialChart {
                    standalone: true,
                    id: "tb-m06-100",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    start_angle: 90.0,
                    end_angle: -10.0,
                }
                RadialChart {
                    standalone: true,
                    id: "tb-m06-180",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    start_angle: 90.0,
                    end_angle: -90.0,
                }
                RadialChart {
                    standalone: true,
                    id: "tb-m06-250",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    start_angle: 90.0,
                    end_angle: -160.0,
                }
                RadialChart {
                    standalone: true,
                    id: "tb-m06-full",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    start_angle: 90.0,
                    end_angle: -270.0,
                }
                RadialChart {
                    standalone: true,
                    id: "tb-m06-bottom",
                    data,
                    config: Some(cfg),
                    start_angle: 180.0,
                    end_angle: -290.0,
                }
            }
        }
    }

    let html = render_settled(RadialBucketsApp);
    let checks = [
        ("tb-m06-100", Some("tb-m06-180"), "reveal-radial-ccw-100"),
        ("tb-m06-180", Some("tb-m06-250"), "reveal-radial-ccw-180"),
        ("tb-m06-250", Some("tb-m06-full"), "reveal-radial-ccw-250"),
        ("tb-m06-full", Some("tb-m06-bottom"), "reveal-radial-ccw"),
        ("tb-m06-bottom", None, "reveal-radial-ccw-bottom"),
    ];
    for (id, next_opt, expected_entry) in checks {
        let tail = html
            .split(&format!(r#"data-chart="{id}""#))
            .nth(1)
            .unwrap_or_else(|| panic!("missing {id}"));
        let part = match next_opt {
            Some(next_id) => tail
                .split(&format!(r#"data-chart="{next_id}""#))
                .next()
                .unwrap_or(tail),
            None => tail,
        };
        assert!(
            part.contains(&format!(r#"data-chart-entry="{expected_entry}""#)),
            "M-06 ({id}): expected data-chart-entry=\"{expected_entry}\"; got:\n{part}"
        );
    }

    // Every polygon(...) in CHARTOXUS_ANIMATION_CSS must have exact 7 vertices.
    let css = chartoxus::CHARTOXUS_ANIMATION_CSS;
    let mut polygon_count = 0usize;
    let mut rest = css;
    while let Some(start) = rest.find("polygon(") {
        let after = &rest[start + "polygon(".len()..];
        let end = after.find(')').expect("closing ) for polygon(");
        let inner = &after[..end];
        let vertices: Vec<&str> = inner.split(',').collect();
        assert_eq!(
            vertices.len(),
            7,
            "M-06: every sweep keyframe polygon must have exact 7 vertices; got: polygon({inner})"
        );
        polygon_count += 1;
        rest = &after[end + 1..];
    }
    assert!(
        polygon_count >= 90,
        "M-06: expected >= 90 polygon frames across all 6 sweep keyframes, got {polygon_count}"
    );
}

#[test]
fn track_b_m07_bar_diverging_zero_baseline_reveal() {
    #[component]
    fn BarZeroRevealApp() -> Element {
        let mixed = vec![
            ChartDatum::new("Jan").with_value("visitors", 186.0),
            ChartDatum::new("Feb").with_value("visitors", -207.0),
        ];
        let positive = vec![
            ChartDatum::new("Jan").with_value("visitors", 186.0),
            ChartDatum::new("Feb").with_value("visitors", 305.0),
        ];
        let cfg = ChartConfig::new().with_series("visitors", "Visitors", "#3b82f6");
        rsx! {
            div {
                BarChart {
                    standalone: true,
                    id: "tb-m07-vert-neg",
                    data: mixed.clone(),
                    config: Some(cfg.clone()),
                    initial_dimension: Some((400.0, 200.0)),
                    padding: Some(chartoxus::chartcore::Padding::new(0.0, 0.0, 0.0, 0.0)),
                    show_x_axis: false,
                    show_y_axis: false,
                }
                BarChart {
                    standalone: true,
                    id: "tb-m07-horiz-neg",
                    data: mixed,
                    config: Some(cfg.clone()),
                    orientation: BarOrientation::Horizontal,
                    initial_dimension: Some((400.0, 200.0)),
                    padding: Some(chartoxus::chartcore::Padding::new(0.0, 0.0, 0.0, 0.0)),
                    show_x_axis: false,
                    show_y_axis: false,
                }
                BarChart {
                    standalone: true,
                    id: "tb-m07-vert-pos",
                    data: positive,
                    config: Some(cfg),
                    initial_dimension: Some((400.0, 200.0)),
                }
            }
        }
    }

    let html = render_settled(BarZeroRevealApp);

    // Vertical mixed [-207, 186]: nice domain is symmetric or covers both sides; verify reveal-bar-y-zero + transform-origin: 50% <px>px
    let vert_neg = html
        .split(r#"data-chart="tb-m07-vert-neg""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m07-horiz-neg""#).next())
        .expect("vert-neg section");
    assert!(
        vert_neg.contains(r#"data-chart-entry="reveal-bar-y-zero""#),
        "M-07: vertical diverging bar must select reveal-bar-y-zero"
    );
    assert!(
        vert_neg.contains("transform-origin: 50% "),
        "M-07: vertical diverging bar must set transform-origin: 50% <zero_y>px; got:\n{vert_neg}"
    );

    // Horizontal mixed
    let horiz_neg = html
        .split(r#"data-chart="tb-m07-horiz-neg""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m07-vert-pos""#).next())
        .expect("horiz-neg section");
    assert!(
        horiz_neg.contains(r#"data-chart-entry="reveal-bar-x-zero""#),
        "M-07: horizontal diverging bar must select reveal-bar-x-zero"
    );
    assert!(
        horiz_neg.contains("px 50%;"),
        "M-07: horizontal diverging bar must set transform-origin: <zero_x>px 50%; got:\n{horiz_neg}"
    );

    // All-positive vertical keeps reveal-bar-y with no transform-origin
    let vert_pos = html
        .split(r#"data-chart="tb-m07-vert-pos""#)
        .nth(1)
        .expect("vert-pos section");
    assert!(
        vert_pos.contains(r#"data-chart-entry="reveal-bar-y""#),
        "M-07: all-positive vertical bar must keep reveal-bar-y"
    );
    assert!(
        !vert_pos.contains("transform-origin:"),
        "M-07: all-positive bar must not emit transform-origin"
    );
}

#[test]
fn track_b_m08_radar_no_opacity_reversed_clip_and_frame1_default_anchors() {
    // M-08a: cx-reveal-radar has zero opacity rules
    let css = chartoxus::CHARTOXUS_ANIMATION_CSS;
    let radar_start = css
        .find("@keyframes cx-reveal-radar")
        .expect("cx-reveal-radar keyframe");
    let radar_end = css[radar_start..]
        .find("\n}\n")
        .map(|o| radar_start + o + 2)
        .expect("end of cx-reveal-radar");
    let radar_block = &css[radar_start..radar_end];
    assert!(
        !radar_block.contains("opacity:"),
        "M-08a: cx-reveal-radar must have zero opacity rules; got:\n{radar_block}"
    );

    // M-08b: reversed: true on AreaChart and LineChart selects reveal-x-reverse
    #[component]
    fn ReversedAndDefaultAnchorApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
            ChartDatum::new("Mar").with_value("desktop", 150.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");

        // Sibling TooltipAnchor with outer provide_chart_context
        #[component]
        fn SiblingTooltipContainer() -> Element {
            let data = vec![
                ChartDatum::new("Jan").with_value("desktop", 100.0),
                ChartDatum::new("Feb").with_value("desktop", 200.0),
                ChartDatum::new("Mar").with_value("desktop", 150.0),
            ];
            let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
            let _ctx = provide_chart_context(
                cfg,
                ChartDataset::from_datums(data),
                Some("tb-m08d-sibling".to_owned()),
                (400.0, 200.0),
            );
            rsx! {
                div {
                    "data-tb-sibling-wrap": "",
                    BarChart {
                        padding: Some(chartoxus::chartcore::Padding::new(0.0, 0.0, 0.0, 0.0)),
                        show_x_axis: false,
                        show_y_axis: false,
                    }
                    TooltipAnchor {
                        default_index: Some(0),
                        div { "Sibling Tooltip" }
                    }
                }
            }
        }

        rsx! {
            div {
                AreaChart {
                    standalone: true,
                    id: "tb-m08b-area",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    reversed: true,
                }
                LineChart {
                    standalone: true,
                    id: "tb-m08b-line",
                    data: data.clone(),
                    config: Some(cfg.clone()),
                    reversed: true,
                }
                BarChart {
                    standalone: true,
                    id: "tb-m08d-embedded",
                    data,
                    config: Some(cfg),
                    initial_dimension: Some((400.0, 200.0)),
                    padding: Some(chartoxus::chartcore::Padding::new(0.0, 0.0, 0.0, 0.0)),
                    show_x_axis: false,
                    show_y_axis: false,
                    tooltip: rsx! { div { "Embedded Tooltip" } },
                    above_marks: rsx! {
                        // Register default_index=0 synchronously on Frame 1 via embedded TooltipAnchor below
                    },
                }
                SiblingTooltipContainer {}
            }
        }
    }

    // Render Frame 1 SSR WITHOUT running use_effect (rebuild_in_place only, no render_immediate).
    let mut vdom = VirtualDom::new(ReversedAndDefaultAnchorApp);
    vdom.rebuild_in_place();
    let frame1_html = dioxus_ssr::render(&vdom);

    let area = frame1_html
        .split(r#"data-chart="tb-m08b-area""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m08b-line""#).next())
        .expect("tb-m08b-area section");
    assert!(
        area.contains(r#"data-chart-entry="reveal-x-reverse""#),
        "M-08b: AreaChart reversed=true must select reveal-x-reverse"
    );

    let line = frame1_html
        .split(r#"data-chart="tb-m08b-line""#)
        .nth(1)
        .and_then(|s| s.split(r#"data-chart="tb-m08d-embedded""#).next())
        .expect("tb-m08b-line section");
    assert!(
        line.contains(r#"data-chart-entry="reveal-x-reverse""#),
        "M-08b: LineChart reversed=true must select reveal-x-reverse"
    );

    // Sibling TooltipAnchor with default_index=Some(0) resolves datum 0 X (not plot center 200.0!)
    // on Frame 1 SSR without use_effect.
    // Plot width=400, 3 bars -> datum 0 is in left third (~72px), so translate X = anchor.x + gap (~82px),
    // whereas plot center fallback would be 200 + 10 = 210px.
    let sibling = frame1_html
        .split(r#"data-tb-sibling-wrap="""#)
        .nth(1)
        .expect("sibling wrapper");
    assert!(
        sibling.contains("visibility: visible;"),
        "M-08d: sibling TooltipAnchor default_index must be visible on Frame 1 SSR"
    );
    assert!(
        !sibling.contains("translate(210.00px,"),
        "M-08d: sibling TooltipAnchor must resolve datum 0 anchor via sync_datum_anchors instead of plot center fallback; got:\n{sibling}"
    );

    // Embedded TooltipAnchor with default_index=Some(0) passed directly via default_anchors
    #[component]
    fn EmbeddedDefaultTooltipApp() -> Element {
        let data = vec![
            ChartDatum::new("Jan").with_value("desktop", 100.0),
            ChartDatum::new("Feb").with_value("desktop", 200.0),
            ChartDatum::new("Mar").with_value("desktop", 150.0),
        ];
        let cfg = ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6");
        let ctx = provide_chart_context(
            cfg,
            ChartDataset::from_datums(data),
            Some("tb-m08d-emb-direct".to_owned()),
            (400.0, 200.0),
        );
        // Set default_index synchronously before BarChart renders embedded TooltipAnchor
        let mut default_idx = ctx.default_index;
        if default_idx.peek().is_none() {
            default_idx.set(Some(0));
        }
        rsx! {
            BarChart {
                padding: Some(chartoxus::chartcore::Padding::new(0.0, 0.0, 0.0, 0.0)),
                show_x_axis: false,
                show_y_axis: false,
                tooltip: rsx! { div { "Embedded Direct Tooltip" } },
            }
        }
    }

    let mut emb_vdom = VirtualDom::new(EmbeddedDefaultTooltipApp);
    emb_vdom.rebuild_in_place();
    let emb_html = dioxus_ssr::render(&emb_vdom);
    assert!(
        emb_html.contains("visibility: visible;"),
        "M-08d: embedded TooltipAnchor with default_index must be visible on Frame 1 SSR"
    );
    assert!(
        !emb_html.contains("translate(210.00px,"),
        "M-08d: embedded TooltipAnchor must resolve datum 0 anchor via default_anchors instead of plot center fallback; got:\n{emb_html}"
    );
}
