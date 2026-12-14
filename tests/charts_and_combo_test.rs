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
    assert!(html.contains("data-chart-active-halo"));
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
