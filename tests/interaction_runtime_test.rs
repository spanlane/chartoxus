use chartoxus::chartcore::{
    ActiveAnchor, CartesianLayout, ChartConfig, ChartDataset, ChartDatum, InteractionAction,
    Padding, PieLayoutParams, RadialLayoutParams, compute_pie_slices, compute_radial_bars,
};
use chartoxus::{
    Chart, Highlight, PointerHitSpec, Svg, TooltipAnchor, provide_chart_context,
};
use dioxus::prelude::*;

fn sample_dataset() -> ChartDataset {
    ChartDataset::from_datums(vec![
        ChartDatum::new("Jan").with_value("desktop", 100.0),
        ChartDatum::new("Feb").with_value("desktop", 220.0),
        ChartDatum::new("Mar").with_value("desktop", 160.0),
    ])
}

/// Defect #11: `<TooltipAnchor>` emits pixel `translate(...)` style clamped
/// strictly inside plot bounds (with zero percentage-mode code) and hides when
/// `suppressed: true` while `<Highlight>` still renders.
#[test]
fn tooltip_anchor_pixel_clamp_and_suppressed_behavior() {
    #[derive(Props, Clone, PartialEq)]
    struct CaseProps {
        suppressed: bool,
        anchor_x: f64,
        anchor_y: f64,
        plot_offset: (f64, f64),
    }

    #[component]
    fn CaseApp(props: CaseProps) -> Element {
        let mut ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("tt-case".to_owned()),
            (400.0, 240.0),
        );
        let suppressed = props.suppressed;
        let ax = props.anchor_x;
        let ay = props.anchor_y;
        let (ox, oy) = props.plot_offset;

        use_hook(move || {
            ctx.set_plot_offset(ox, oy);
            ctx.dispatch(InteractionAction::PointerHover {
                index: 2,
                series: Some("desktop".to_owned()),
                anchor: Some(ActiveAnchor::new(ax, ay)),
            });
            if suppressed {
                let mut state = ctx.interaction.peek().clone();
                state.suppressed = true;
                ctx.interaction.set(state);
            }
        });

        rsx! {
            Chart {
                initial_dimension: (400.0, 240.0),
                Svg {
                    Highlight { show_line: true, show_band: true }
                }
                TooltipAnchor {
                    tooltip_size: (140.0, 70.0),
                    gap: 12.0,
                    div { "Tooltip Body" }
                }
            }
        }
    }

    // 1. Active, unsuppressed near right-bottom edge -> flips/clamps inside bounds + adds plot_offset.
    let mut vdom_visible = VirtualDom::new_with_props(
        CaseApp,
        CaseProps {
            suppressed: false,
            anchor_x: 385.0,
            anchor_y: 205.0,
            plot_offset: (0.0, 24.0),
        },
    );
    vdom_visible.rebuild_in_place();
    let html_visible = dioxus_ssr::render(&vdom_visible);

    assert!(
        html_visible.contains("data-chart-tooltip-anchor"),
        "TooltipAnchor must render when active and not suppressed; got: {html_visible}"
    );
    assert!(
        html_visible.contains("transform: translate(")
            && html_visible.contains("px, ")
            && !html_visible.contains("left: 50")
            && !html_visible.contains("%,"),
        "TooltipAnchor must emit pixel translate(...) with zero percentage positioning; got: {html_visible}"
    );
    assert!(
        html_visible.contains("data-chart-highlight-line")
            && html_visible.contains("data-chart-highlight-band"),
        "Highlight must render cursor line and band when active; got: {html_visible}"
    );

    // Parse translate(Xpx, Ypx) and confirm clamped within canvas + plot_offset.
    let marker = "transform: translate(";
    let start = html_visible.find(marker).expect("translate marker") + marker.len();
    let end = html_visible[start..].find(')').expect("closing paren") + start;
    let coords: Vec<f64> = html_visible[start..end]
        .split(',')
        .map(|part| part.trim().trim_end_matches("px").parse::<f64>().unwrap())
        .collect();
    assert_eq!(coords.len(), 2);
    // Clamped inside [plot_x, plot_x + plot_width - 140] => <= 400 - 12 - 140 = 248.
    assert!(
        coords[0] >= 40.0 && coords[0] <= 260.0,
        "expected flipped/clamped X in [40, 260], got {}",
        coords[0]
    );
    // Plot offset Y = 24.0 added to clamped Y.
    assert!(
        coords[1] >= 24.0 && coords[1] <= 240.0,
        "expected flipped/clamped Y + offset in [24, 240], got {}",
        coords[1]
    );

    // 2. Active with `suppressed: true` -> TooltipAnchor hides, Highlight STILL renders!
    let mut vdom_suppressed = VirtualDom::new_with_props(
        CaseApp,
        CaseProps {
            suppressed: true,
            anchor_x: 200.0,
            anchor_y: 100.0,
            plot_offset: (0.0, 0.0),
        },
    );
    vdom_suppressed.rebuild_in_place();
    let html_suppressed = dioxus_ssr::render(&vdom_suppressed);

    assert!(
        !html_suppressed.contains("data-chart-tooltip-anchor"),
        "TooltipAnchor must hide when interaction.suppressed is true; got: {html_suppressed}"
    );
    assert!(
        html_suppressed.contains("data-chart-highlight-line"),
        "Highlight must still render when interaction.suppressed is true; got: {html_suppressed}"
    );
}

/// Hover vs click-pin and keyboard focus/activate/blur/escape transitions on `ChartContext`.
#[test]
fn interaction_dispatch_hover_pin_keyboard_and_escape() {
    #[component]
    fn App() -> Element {
        let mut ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("int-test".to_owned()),
            (400.0, 240.0),
        );

        let report = use_hook(move || {
            let mut log = Vec::new();
            // Hover -> click-pin -> PointerLeave preserves pin.
            ctx.dispatch(InteractionAction::PointerHover {
                index: 1,
                series: None,
                anchor: Some(ActiveAnchor::new(180.0, 80.0)),
            });
            ctx.dispatch(InteractionAction::DatumClick {
                index: 1,
                series: None,
                anchor: Some(ActiveAnchor::new(180.0, 80.0)),
            });
            ctx.dispatch(InteractionAction::PointerLeave);
            log.push(format!(
                "after_leave={:?}:pinned={}",
                ctx.active_index(),
                ctx.is_pinned()
            ));

            // Escape clears both hover and pin.
            ctx.dispatch(InteractionAction::Escape);
            log.push(format!(
                "after_escape={:?}:pinned={}",
                ctx.active_index(),
                ctx.is_pinned()
            ));

            // Keyboard focus -> activate (pin) -> blur retains pin.
            ctx.dispatch(InteractionAction::KeyboardFocus {
                index: 2,
                series: Some("desktop".to_owned()),
                anchor: Some(ActiveAnchor::new(280.0, 90.0)),
            });
            ctx.dispatch(InteractionAction::KeyboardActivate {
                index: 2,
                series: Some("desktop".to_owned()),
                anchor: Some(ActiveAnchor::new(280.0, 90.0)),
            });
            ctx.dispatch(InteractionAction::KeyboardBlur);
            log.push(format!(
                "after_kb_blur={:?}:pinned={}",
                ctx.active_index(),
                ctx.is_pinned()
            ));

            // ClampToLen clears out-of-bounds pinned datum index while keeping pinned series.
            ctx.dispatch(InteractionAction::ClampToLen(2));
            log.push(format!(
                "after_clamp={:?}:datum_pinned={}:series={}",
                ctx.active_index(),
                ctx.interaction.read().is_datum_pinned(),
                ctx.active_series().as_deref().unwrap_or("none"),
            ));

            log.join("|")
        });

        rsx! {
            div { "data-log": "{report}" }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    assert!(
        html.contains(
            "after_leave=Some(1):pinned=true|after_escape=None:pinned=false|after_kb_blur=Some(2):pinned=true|after_clamp=None:datum_pinned=false:series=desktop"
        ),
        "unexpected interaction transition log: {html}"
    );
}

/// `PointerHitSpec::resolve` handles CartesianBand, HorizontalBand, PolarPie,
/// PolarRadar, and PolarRadial (including partial gauge empty-half rejection).
#[test]
fn pointer_hit_spec_resolves_cartesian_and_polar_geometries() {
    let layout = CartesianLayout::new(400.0, 240.0, Padding::new(12.0, 12.0, 28.0, 48.0));

    // CartesianBand
    let cart = PointerHitSpec::CartesianBand {
        centers: vec![100.0, 200.0, 300.0],
        anchors: vec![(100.0, 80.0), (200.0, 60.0), (300.0, 120.0)],
    };
    let hit = cart.resolve(210.0, 100.0, &layout);
    assert_eq!(hit, Some((1, ActiveAnchor::new(200.0, 60.0))));
    assert_eq!(cart.resolve(210.0, 2.0, &layout), None);

    // HorizontalBand
    let horiz = PointerHitSpec::HorizontalBand {
        centers: vec![50.0, 120.0, 180.0],
        anchors: vec![(200.0, 50.0), (260.0, 120.0), (180.0, 180.0)],
    };
    assert_eq!(
        horiz.resolve(150.0, 118.0, &layout),
        Some((1, ActiveAnchor::new(260.0, 120.0)))
    );

    // PolarPie
    let pie_ds = ChartDataset::from_datums(vec![
        ChartDatum::new("A").with_value("v", 50.0),
        ChartDatum::new("B").with_value("v", 50.0),
    ]);
    let slices = compute_pie_slices(
        &pie_ds,
        "v",
        &PieLayoutParams {
            cx: 150.0,
            cy: 150.0,
            inner_radius: 40.0,
            outer_radius: 100.0,
            ..Default::default()
        },
    );
    let pie_spec = PointerHitSpec::PolarPie {
        cx: 150.0,
        cy: 150.0,
        slices,
    };
    // Donut hole returns None.
    assert_eq!(pie_spec.resolve(150.0, 150.0, &layout), None);
    // 3 o'clock (inside first 0..180 deg slice) returns Some(0).
    assert_eq!(pie_spec.resolve(220.0, 150.0, &layout).map(|(i, _)| i), Some(0));

    // PolarRadar
    let radar_spec = PointerHitSpec::PolarRadar {
        cx: 150.0,
        cy: 150.0,
        max_radius: 90.0,
        anchors: vec![(150.0, 60.0), (240.0, 150.0), (150.0, 240.0), (60.0, 150.0)],
    };
    assert_eq!(
        radar_spec.resolve(150.0, 90.0, &layout),
        Some((0, ActiveAnchor::new(150.0, 60.0)))
    );

    // PolarRadial partial 180° gauge (-90°..90°): bottom empty half returns None.
    let radial_ds = ChartDataset::from_datums(vec![ChartDatum::new("G").with_value("v", 100.0)]);
    let bars = compute_radial_bars(
        &radial_ds,
        "v",
        &RadialLayoutParams {
            cx: 150.0,
            cy: 150.0,
            inner_radius: 60.0,
            outer_radius: 90.0,
            start_angle_deg: -90.0,
            end_angle_deg: 90.0,
            ..Default::default()
        },
    );
    let radial_spec = PointerHitSpec::PolarRadial {
        cx: 150.0,
        cy: 150.0,
        bars,
        hit_track: false,
    };
    // 12 o'clock (top) is inside -90..90 -> hit.
    assert_eq!(
        radial_spec.resolve(150.0, 75.0, &layout).map(|(i, _)| i),
        Some(0)
    );
    // 6 o'clock (bottom empty half) -> None.
    assert_eq!(radial_spec.resolve(150.0, 225.0, &layout), None);
}
