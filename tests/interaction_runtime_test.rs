use chartoxus::chartcore::{
    ActiveAnchor, CartesianLayout, ChartConfig, ChartDataset, ChartDatum, InteractionAction,
    Padding, PieLayoutParams, RadialLayoutParams, compute_pie_slices, compute_radial_bars,
};
use chartoxus::{
    AreaChart, BarChart, Chart, Highlight, LineChart, PointerHitSpec, Svg, TooltipAnchor,
    provide_chart_context,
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
        html_visible.contains("data-chart-tooltip-anchor")
            && html_visible.contains("visibility: visible;")
            && html_visible.contains("Tooltip Body"),
        "TooltipAnchor must render visibly when active and not suppressed; got: {html_visible}"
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
    // Clamped inside [plot_x, plot_x + plot_width - 140] => <= 400 - 5 - 140 = 255.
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

    // 2. Active with `suppressed: true` -> TooltipAnchor stays persistently mounted
    //    at (0, 0) with `visibility: hidden` and empty children; Highlight STILL renders!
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
        html_suppressed.contains("data-chart-tooltip-anchor")
            && html_suppressed.contains("visibility: hidden;")
            && html_suppressed.contains("transform: translate(0px, 0px);")
            && html_suppressed.contains("transition: none;")
            && !html_suppressed.contains("Tooltip Body"),
        "TooltipAnchor must stay persistently hidden at (0,0) with empty children when suppressed; got: {html_suppressed}"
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

    // CartesianBand: snaps X to category center, tracks live pointer Y within plot bounds.
    let cart = PointerHitSpec::CartesianBand {
        centers: vec![100.0, 200.0, 300.0],
        anchors: vec![(100.0, 80.0), (200.0, 60.0), (300.0, 120.0)],
    };
    let hit = cart.resolve(210.0, 100.0, &layout);
    assert_eq!(hit, Some((1, ActiveAnchor::new(200.0, 100.0))));
    // Vertical pointer move within same category tracks live Y.
    assert_eq!(
        cart.resolve(210.0, 150.0, &layout),
        Some((1, ActiveAnchor::new(200.0, 150.0)))
    );
    // Exact plot_y boundaries succeed and stay clamped to [plot_y, plot_y + plot_height].
    assert_eq!(
        cart.resolve(210.0, layout.plot_y, &layout),
        Some((1, ActiveAnchor::new(200.0, layout.plot_y)))
    );
    assert_eq!(
        cart.resolve(210.0, layout.plot_y + layout.plot_height, &layout),
        Some((1, ActiveAnchor::new(200.0, layout.plot_y + layout.plot_height)))
    );
    // Out-of-bounds Y returns None.
    assert_eq!(cart.resolve(210.0, 2.0, &layout), None);
    assert_eq!(
        cart.resolve(210.0, layout.plot_y + layout.plot_height + 5.0, &layout),
        None
    );

    // HorizontalBand: tracks live pointer X within plot bounds, snaps Y to category center.
    let horiz = PointerHitSpec::HorizontalBand {
        centers: vec![50.0, 120.0, 180.0],
        anchors: vec![(200.0, 50.0), (260.0, 120.0), (180.0, 180.0)],
    };
    assert_eq!(
        horiz.resolve(150.0, 118.0, &layout),
        Some((1, ActiveAnchor::new(150.0, 120.0)))
    );
    assert_eq!(
        horiz.resolve(260.0, 118.0, &layout),
        Some((1, ActiveAnchor::new(260.0, 120.0)))
    );
    assert_eq!(horiz.resolve(10.0, 118.0, &layout), None);

    // PolarPie: tracks live (px, py) anchor when hit.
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
    // 3 o'clock (inside first 0..180 deg slice) returns Some((0, live(220, 150))).
    assert_eq!(
        pie_spec.resolve(220.0, 150.0, &layout),
        Some((0, ActiveAnchor::new(220.0, 150.0)))
    );

    // PolarRadar: tracks live (px, py) anchor when hit.
    let radar_spec = PointerHitSpec::PolarRadar {
        cx: 150.0,
        cy: 150.0,
        max_radius: 90.0,
        anchors: vec![(150.0, 60.0), (240.0, 150.0), (150.0, 240.0), (60.0, 150.0)],
    };
    assert_eq!(
        radar_spec.resolve(150.0, 90.0, &layout),
        Some((0, ActiveAnchor::new(150.0, 90.0)))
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
    // 12 o'clock (top) is inside -90..90 -> hit with live (px, py) anchor.
    assert_eq!(
        radial_spec.resolve(150.0, 75.0, &layout),
        Some((0, ActiveAnchor::new(150.0, 75.0)))
    );
    // 6 o'clock (bottom empty half) -> None.
    assert_eq!(radial_spec.resolve(150.0, 225.0, &layout), None);
}

/// `TooltipAnchor` lifecycle for both `animate_on_enter: true` (default) and
/// `animate_on_enter: false`, plus `transition_duration_ms: 0`:
/// - Wrapper `<div data-chart-tooltip-anchor>` stays persistently mounted even when inactive,
///   at `translate(0px, 0px)` with `visibility: hidden; transition: none;` and empty children.
/// - `animate_on_enter: true` emits `transition: transform {ms}ms ease;` from Frame 1 so entry
///   animates smoothly from `(0px, 0px)` to `(abs_x, abs_y)`.
/// - `animate_on_enter: false` suppresses Frame 1 (`transition: none;`) until the anchor moves,
///   and resets back to `transition: none;` after `PointerLeave` -> reopen.
/// - `transition_duration_ms: 0` keeps `transition: none;` in all modes.
#[test]
fn tooltip_anchor_transition_lifecycle() {
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct Harness {
        ctx: Rc<RefCell<Option<chartoxus::ChartContext>>>,
        transition_duration_ms: u32,
        animate_on_enter: bool,
        start_active: bool,
    }

    impl PartialEq for Harness {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.ctx, &other.ctx)
                && self.transition_duration_ms == other.transition_duration_ms
                && self.animate_on_enter == other.animate_on_enter
                && self.start_active == other.start_active
        }
    }

    #[component]
    fn LifecycleApp(harness: Harness) -> Element {
        let mut ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("tt-lifecycle".to_owned()),
            (400.0, 240.0),
        );
        let slot = harness.ctx.clone();
        let start_active = harness.start_active;
        use_hook(move || {
            if start_active {
                ctx.dispatch(InteractionAction::PointerHover {
                    index: 0,
                    series: Some("desktop".to_owned()),
                    anchor: Some(ActiveAnchor::new(100.0, 100.0)),
                });
            }
            *slot.borrow_mut() = Some(ctx);
        });

        rsx! {
            Chart {
                initial_dimension: (400.0, 240.0),
                TooltipAnchor {
                    tooltip_size: (140.0, 70.0),
                    gap: 12.0,
                    transition_duration_ms: harness.transition_duration_ms,
                    animate_on_enter: harness.animate_on_enter,
                    div { "Tooltip Body" }
                }
            }
        }
    }

    // --- Mode A: animate_on_enter: true (default Recharts-style entry from (0,0)) ---
    let ctx_enter = Rc::new(RefCell::new(None));
    let mut vdom_enter = VirtualDom::new_with_props(
        LifecycleApp,
        LifecycleAppProps {
            harness: Harness {
                ctx: ctx_enter.clone(),
                transition_duration_ms: 400,
                animate_on_enter: true,
                start_active: false,
            },
        },
    );
    vdom_enter.rebuild_in_place();

    // Inactive initial mount: persistent wrapper at (0px, 0px), hidden, no transition, no children.
    let html_enter_idle = dioxus_ssr::render(&vdom_enter);
    assert!(
        html_enter_idle.contains("data-chart-tooltip-anchor")
            && html_enter_idle.contains("transform: translate(0px, 0px);")
            && html_enter_idle.contains("visibility: hidden;")
            && html_enter_idle.contains("transition: none;")
            && html_enter_idle.contains("z-index: 50;")
            && !html_enter_idle.contains("Tooltip Body"),
        "Inactive TooltipAnchor must persist at (0,0) hidden with empty children; got: {html_enter_idle}"
    );

    // Frame 1 entry: immediately animates from (0,0) -> (abs_x, abs_y) with 400ms ease.
    vdom_enter.in_runtime(|| {
        let mut ctx = ctx_enter.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerHover {
            index: 0,
            series: Some("desktop".to_owned()),
            anchor: Some(ActiveAnchor::new(100.0, 100.0)),
        });
    });
    vdom_enter.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_enter_frame1 = dioxus_ssr::render(&vdom_enter);
    assert!(
        html_enter_frame1.contains("data-chart-tooltip-anchor")
            && html_enter_frame1.contains("visibility: visible;")
            && html_enter_frame1.contains("transition: transform 400ms ease;")
            && !html_enter_frame1.contains("transform: translate(0px, 0px);")
            && html_enter_frame1.contains("Tooltip Body"),
        "animate_on_enter: true must animate from Frame 1; got: {html_enter_frame1}"
    );

    // PointerLeave resets back to persistent hidden (0,0) with transition: none.
    vdom_enter.in_runtime(|| {
        let mut ctx = ctx_enter.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerLeave);
    });
    vdom_enter.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_enter_left = dioxus_ssr::render(&vdom_enter);
    assert!(
        html_enter_left.contains("data-chart-tooltip-anchor")
            && html_enter_left.contains("transform: translate(0px, 0px);")
            && html_enter_left.contains("visibility: hidden;")
            && html_enter_left.contains("transition: none;")
            && !html_enter_left.contains("Tooltip Body"),
        "PointerLeave must reset persistent anchor to hidden (0,0); got: {html_enter_left}"
    );

    // Reopen with animate_on_enter: true animates on Frame 1 again.
    vdom_enter.in_runtime(|| {
        let mut ctx = ctx_enter.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerHover {
            index: 2,
            series: Some("desktop".to_owned()),
            anchor: Some(ActiveAnchor::new(300.0, 140.0)),
        });
    });
    vdom_enter.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_enter_reopen = dioxus_ssr::render(&vdom_enter);
    assert!(
        html_enter_reopen.contains("visibility: visible;")
            && html_enter_reopen.contains("transition: transform 400ms ease;")
            && html_enter_reopen.contains("Tooltip Body"),
        "Reopen with animate_on_enter: true must animate immediately; got: {html_enter_reopen}"
    );

    // --- Mode B: animate_on_enter: false (Frame-1 suppression preserved) ---
    let ctx_slot = Rc::new(RefCell::new(None));
    let mut vdom = VirtualDom::new_with_props(
        LifecycleApp,
        LifecycleAppProps {
            harness: Harness {
                ctx: ctx_slot.clone(),
                transition_duration_ms: 400,
                animate_on_enter: false,
                start_active: true,
            },
        },
    );
    vdom.rebuild_in_place();

    // Frame 1: initial mount -> transition: none;
    let html_frame1 = dioxus_ssr::render(&vdom);
    assert!(
        html_frame1.contains("data-chart-tooltip-anchor")
            && html_frame1.contains("visibility: visible;"),
        "Frame 1 must render visible TooltipAnchor; got: {html_frame1}"
    );
    assert!(
        html_frame1.contains("transition: none;"),
        "Frame 1 with animate_on_enter: false must emit `transition: none;`; got: {html_frame1}"
    );

    // Frame 1b: re-render at the exact same anchor -> still transition: none;
    vdom.in_runtime(|| {
        let mut ctx = ctx_slot.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerHover {
            index: 0,
            series: Some("desktop".to_owned()),
            anchor: Some(ActiveAnchor::new(100.0, 100.0)),
        });
    });
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_frame1b = dioxus_ssr::render(&vdom);
    assert!(
        html_frame1b.contains("transition: none;"),
        "Same-anchor re-render must keep `transition: none;`; got: {html_frame1b}"
    );

    // Frame 2: anchor move -> transition: transform 400ms ease;
    vdom.in_runtime(|| {
        let mut ctx = ctx_slot.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerHover {
            index: 1,
            series: Some("desktop".to_owned()),
            anchor: Some(ActiveAnchor::new(200.0, 120.0)),
        });
    });
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_frame2 = dioxus_ssr::render(&vdom);
    assert!(
        html_frame2.contains("transition: transform 400ms ease;"),
        "Anchor move must emit `transition: transform 400ms ease;`; got: {html_frame2}"
    );

    // Frame 3: move back to initial anchor while still active -> still animates!
    vdom.in_runtime(|| {
        let mut ctx = ctx_slot.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerHover {
            index: 0,
            series: Some("desktop".to_owned()),
            anchor: Some(ActiveAnchor::new(100.0, 100.0)),
        });
    });
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_frame3 = dioxus_ssr::render(&vdom);
    assert!(
        html_frame3.contains("transition: transform 400ms ease;"),
        "Returning to initial anchor while still active must retain transition; got: {html_frame3}"
    );

    // Inactive: PointerLeave hides persistent wrapper at (0,0) and resets transition state.
    vdom.in_runtime(|| {
        let mut ctx = ctx_slot.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerLeave);
    });
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_inactive = dioxus_ssr::render(&vdom);
    assert!(
        html_inactive.contains("data-chart-tooltip-anchor")
            && html_inactive.contains("visibility: hidden;")
            && html_inactive.contains("transform: translate(0px, 0px);")
            && !html_inactive.contains("Tooltip Body"),
        "Inactive state must hide persistent TooltipAnchor with empty children; got: {html_inactive}"
    );

    // Reopen: PointerHover resets back to `transition: none;`.
    vdom.in_runtime(|| {
        let mut ctx = ctx_slot.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerHover {
            index: 2,
            series: Some("desktop".to_owned()),
            anchor: Some(ActiveAnchor::new(300.0, 140.0)),
        });
    });
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_reopen = dioxus_ssr::render(&vdom);
    assert!(
        html_reopen.contains("data-chart-tooltip-anchor")
            && html_reopen.contains("visibility: visible;")
            && html_reopen.contains("transition: none;"),
        "Reopening TooltipAnchor after inactive must reset to `transition: none;`; got: {html_reopen}"
    );

    // Zero duration disables transition even with animate_on_enter: true and after anchor moves.
    let ctx_slot_zero = Rc::new(RefCell::new(None));
    let mut vdom_zero = VirtualDom::new_with_props(
        LifecycleApp,
        LifecycleAppProps {
            harness: Harness {
                ctx: ctx_slot_zero.clone(),
                transition_duration_ms: 0,
                animate_on_enter: true,
                start_active: true,
            },
        },
    );
    vdom_zero.rebuild_in_place();
    vdom_zero.in_runtime(|| {
        let mut ctx = ctx_slot_zero.borrow().expect("chart context");
        ctx.dispatch(InteractionAction::PointerHover {
            index: 1,
            series: Some("desktop".to_owned()),
            anchor: Some(ActiveAnchor::new(200.0, 120.0)),
        });
    });
    vdom_zero.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_zero = dioxus_ssr::render(&vdom_zero);
    assert!(
        html_zero.contains("transition: none;"),
        "transition_duration_ms = 0 must disable transition; got: {html_zero}"
    );
}

/// `<Highlight>` uses full category slot `step()` width (clamped to plot bounds)
/// and CSS-overridable presentation attributes without hardcoded `fill-opacity`
/// or `stroke-opacity`.
#[test]
fn highlight_full_slot_step_width_and_css_overridable_attrs() {
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct ScaleCapture {
        expected_step: Rc<RefCell<f64>>,
        expected_bandwidth: Rc<RefCell<f64>>,
    }

    impl PartialEq for ScaleCapture {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.expected_step, &other.expected_step)
        }
    }

    #[component]
    fn HighlightApp(capture: ScaleCapture) -> Element {
        let mut ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("hl-step".to_owned()),
            (400.0, 240.0),
        );
        let step_slot = capture.expected_step.clone();
        let bw_slot = capture.expected_bandwidth.clone();
        use_hook(move || {
            let scale = ctx.category_band_scale(0.2, 0.1);
            *step_slot.borrow_mut() = scale.step();
            *bw_slot.borrow_mut() = scale.bandwidth();
            ctx.dispatch(InteractionAction::PointerHover {
                index: 1,
                series: Some("desktop".to_owned()),
                anchor: Some(ActiveAnchor::new(200.0, 100.0)),
            });
        });

        rsx! {
            Chart {
                initial_dimension: (400.0, 240.0),
                Svg {
                    Highlight { show_line: true, show_band: true }
                }
            }
        }
    }

    let expected_step = Rc::new(RefCell::new(0.0));
    let expected_bandwidth = Rc::new(RefCell::new(0.0));
    let mut vdom = VirtualDom::new_with_props(
        HighlightApp,
        HighlightAppProps {
            capture: ScaleCapture {
                expected_step: expected_step.clone(),
                expected_bandwidth: expected_bandwidth.clone(),
            },
        },
    );
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    let step = *expected_step.borrow();
    let bw = *expected_bandwidth.borrow();
    assert!(step > bw, "step ({step}) must exceed bandwidth ({bw})");

    let expected_w_attr = format!(r#"width="{step:.2}""#);
    assert!(
        html.contains(&expected_w_attr),
        "Highlight band must use full-slot step width ({expected_w_attr}); got: {html}"
    );
    assert!(
        html.contains(r#"style="color: var(--muted, #f4f4f5);""#)
            && html.contains(r#"fill="currentColor""#)
            && html.contains(r#"fill-opacity="0.5""#),
        "Highlight band must use Blitz-safe currentColor fill with fill-opacity 0.5; got: {html}"
    );
    assert!(
        html.contains(r#"style="color: var(--border, #e4e4e7);""#)
            && html.contains(r#"stroke="currentColor""#),
        "Highlight line must use Blitz-safe currentColor stroke; got: {html}"
    );
    assert!(
        !html.contains("stroke-opacity"),
        "Highlight line must not hardcode stroke-opacity; got: {html}"
    );
}

/// `ChartContext::set_tooltip_cursor` couples tooltip cursor preference to
/// `BarChart` (enabling band when `Some(true)`), `AreaChart`, and `LineChart`
/// (disabling cursor line when `Some(false)`).
#[test]
fn tooltip_cursor_registration_controls_bar_area_and_line_highlights() {
    #[derive(Props, Clone, PartialEq)]
    struct CursorCaseProps {
        tooltip_cursor: Option<bool>,
        kind: &'static str,
    }

    #[component]
    fn CursorCaseApp(props: CursorCaseProps) -> Element {
        let mut ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("cursor-case".to_owned()),
            (400.0, 240.0),
        );
        let cursor_pref = props.tooltip_cursor;
        use_hook(move || {
            ctx.set_tooltip_cursor(cursor_pref);
            ctx.dispatch(InteractionAction::PointerHover {
                index: 1,
                series: Some("desktop".to_owned()),
                anchor: Some(ActiveAnchor::new(200.0, 100.0)),
            });
        });

        match props.kind {
            "bar" => rsx! { BarChart {} },
            "area" => rsx! { AreaChart {} },
            "line" => rsx! { LineChart {} },
            _ => unreachable!(),
        }
    }

    let render_case = |kind: &'static str, tooltip_cursor: Option<bool>| -> String {
        let mut vdom = VirtualDom::new_with_props(
            CursorCaseApp,
            CursorCaseProps {
                tooltip_cursor,
                kind,
            },
        );
        vdom.rebuild_in_place();
        vdom.render_immediate(&mut dioxus::core::NoOpMutations);
        dioxus_ssr::render(&vdom)
    };

    // BarChart: default show_cursor=false -> None=off, Some(true)=on, Some(false)=off.
    assert!(
        !render_case("bar", None).contains("data-chart-highlight-band"),
        "BarChart without tooltip cursor must not render highlight band"
    );
    assert!(
        render_case("bar", Some(true)).contains("data-chart-highlight-band"),
        "BarChart with tooltip_cursor=Some(true) must render highlight band"
    );
    assert!(
        !render_case("bar", Some(false)).contains("data-chart-highlight-band"),
        "BarChart with tooltip_cursor=Some(false) must not render highlight band"
    );

    // AreaChart: default show_cursor=true -> None=on, Some(true)=on, Some(false)=off.
    assert!(
        render_case("area", None).contains("data-chart-highlight-line"),
        "AreaChart with tooltip_cursor=None must render highlight line"
    );
    assert!(
        render_case("area", Some(true)).contains("data-chart-highlight-line"),
        "AreaChart with tooltip_cursor=Some(true) must render highlight line"
    );
    assert!(
        !render_case("area", Some(false)).contains("data-chart-highlight-line"),
        "AreaChart with tooltip_cursor=Some(false) must suppress highlight line"
    );

    // LineChart: default show_cursor=true -> None=on, Some(true)=on, Some(false)=off.
    assert!(
        render_case("line", None).contains("data-chart-highlight-line"),
        "LineChart with tooltip_cursor=None must render highlight line"
    );
    assert!(
        render_case("line", Some(true)).contains("data-chart-highlight-line"),
        "LineChart with tooltip_cursor=Some(true) must render highlight line"
    );
    assert!(
        !render_case("line", Some(false)).contains("data-chart-highlight-line"),
        "LineChart with tooltip_cursor=Some(false) must suppress highlight line"
    );
}

/// `TooltipAnchor::default_index` renders visible on Frame 1 with `transition: none;`,
/// dismisses on `Escape`, and suppresses when `interaction.suppressed` is `true`.
#[test]
fn tooltip_anchor_default_index_frame1_and_escape_dismiss() {
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Clone)]
    struct CtxSlot(Rc<RefCell<Option<chartoxus::ChartContext>>>);
    impl PartialEq for CtxSlot {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    #[component]
    fn DefaultTipApp(slot: CtxSlot) -> Element {
        let ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("default-tip".to_owned()),
            (400.0, 240.0),
        );
        let slot_ref = slot.0.clone();
        use_hook(move || {
            *slot_ref.borrow_mut() = Some(ctx);
        });

        let spec = PointerHitSpec::CartesianBand {
            centers: vec![80.0, 200.0, 320.0],
            anchors: vec![(80.0, 100.0), (200.0, 60.0), (320.0, 90.0)],
        };

        rsx! {
            Chart {
                initial_dimension: (400.0, 240.0),
                chartoxus::PointerOverlay { spec }
                TooltipAnchor {
                    default_index: Some(1),
                    div { "data-default-body": "yes", "Default Frame 1" }
                }
            }
        }
    }

    let slot = Rc::new(RefCell::new(None));
    let mut vdom = VirtualDom::new_with_props(
        DefaultTipApp,
        DefaultTipAppProps {
            slot: CtxSlot(slot.clone()),
        },
    );
    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_frame1 = dioxus_ssr::render(&vdom);

    assert!(
        html_frame1.contains("visibility: visible;")
            && html_frame1.contains("transition: none;")
            && html_frame1.contains(r#"data-default-body="yes""#),
        "TooltipAnchor with default_index must render visible with transition: none on Frame 1; got: {html_frame1}"
    );

    // Dispatch Escape -> default tooltip must dismiss even when no hover/pin was active.
    {
        let mut ctx = slot.borrow().expect("ctx captured");
        ctx.dispatch(InteractionAction::Escape);
    }
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_after_esc = dioxus_ssr::render(&vdom);
    assert!(
        html_after_esc.contains("visibility: hidden;")
            && !html_after_esc.contains(r#"data-default-body="yes""#),
        "Escape must dismiss default_index TooltipAnchor; got: {html_after_esc}"
    );
}

/// `PointerHitSpec::PolarPieRings` resolves `(datum_index, Some(series_key), anchor)`
/// with top-painted ring precedence and computes finite `datum_anchors`.
#[test]
fn polar_pie_rings_resolve_with_series_and_datum_anchors() {
    use chartcore::{CartesianLayout, Padding, PieLayoutParams, PieSort, compute_pie_slices};

    let ds = ChartDataset::from_datums(vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 100.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 100.0)
            .with_value("mobile", 120.0),
    ]);

    let inner = compute_pie_slices(
        &ds,
        "desktop",
        &PieLayoutParams {
            cx: 150.0,
            cy: 150.0,
            inner_radius: 0.0,
            outer_radius: 50.0,
            start_angle_deg: 0.0,
            end_angle_deg: 360.0,
            pad_angle_deg: 0.0,
            corner_radius: 0.0,
            sort: PieSort::None,
            active_index: None,
            active_outer_radius_offset: 0.0,
        },
    );
    let outer = compute_pie_slices(
        &ds,
        "mobile",
        &PieLayoutParams {
            cx: 150.0,
            cy: 150.0,
            inner_radius: 60.0,
            outer_radius: 90.0,
            start_angle_deg: 0.0,
            end_angle_deg: 360.0,
            pad_angle_deg: 0.0,
            corner_radius: 0.0,
            sort: PieSort::None,
            active_index: None,
            active_outer_radius_offset: 0.0,
        },
    );

    let spec = PointerHitSpec::PolarPieRings {
        cx: 150.0,
        cy: 150.0,
        rings: vec![("desktop".to_owned(), inner), ("mobile".to_owned(), outer)],
    };
    let layout = CartesianLayout::new(300.0, 300.0, Padding::new(0.0, 0.0, 0.0, 0.0));

    // Inner ring hit at 3 o'clock (r = 30 -> cx + 30 = 180, cy = 150) -> desktop, datum 0.
    let inner_hit = spec
        .resolve_with_series(180.0, 150.0, &layout)
        .expect("inner ring hit");
    assert_eq!(inner_hit.0, 0);
    assert_eq!(inner_hit.1.as_deref(), Some("desktop"));

    // Outer ring hit at 3 o'clock (r = 75 -> cx + 75 = 225, cy = 150) -> mobile, datum 0.
    let outer_hit = spec
        .resolve_with_series(225.0, 150.0, &layout)
        .expect("outer ring hit");
    assert_eq!(outer_hit.0, 0);
    assert_eq!(outer_hit.1.as_deref(), Some("mobile"));

    // Gap between rings (r = 55) -> None.
    assert!(spec.resolve_with_series(205.0, 150.0, &layout).is_none());

    // datum_anchors indexed by datum_index.
    let anchors = spec.datum_anchors(&layout);
    assert_eq!(anchors.len(), 2);
    assert!(anchors[0].is_some() && anchors[1].is_some());
}

/// `<Highlight category_scale: AxisCategoryScale::Point>` aligns strictly to
/// `PointScale::map_index` in both vertical and horizontal orientations without
/// `BandScale` offset.
#[test]
fn highlight_point_scale_aligns_in_vertical_and_horizontal_orientations() {
    use chartoxus::AxisCategoryScale;
    use chartoxus::chartcore::BarOrientation;

    #[component]
    fn VerticalPointHighlightApp() -> Element {
        let mut ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("hl-point-v".to_owned()),
            (400.0, 240.0),
        );
        use_hook(move || {
            ctx.dispatch(InteractionAction::PointerHover {
                index: 0,
                series: Some("desktop".to_owned()),
                anchor: None,
            });
        });
        rsx! {
            Chart {
                initial_dimension: (400.0, 240.0),
                Svg {
                    Highlight {
                        show_line: true,
                        show_band: false,
                        category_scale: AxisCategoryScale::Point,
                    }
                }
            }
        }
    }

    let mut vdom_v = VirtualDom::new(VerticalPointHighlightApp);
    vdom_v.rebuild_in_place();
    let html_v = dioxus_ssr::render(&vdom_v);
    // Default padding left = 60.0 -> PointScale index 0 sits exactly at x = 60.00.
    assert!(
        html_v.contains("data-chart-highlight-line")
            && html_v.contains(r#"x1="60.00""#)
            && html_v.contains(r#"x2="60.00""#),
        "Vertical Point Highlight index 0 must sit at plot_x=60.00; got: {html_v}"
    );

    #[component]
    fn HorizontalPointHighlightApp() -> Element {
        let mut ctx = provide_chart_context(
            ChartConfig::new().with_series("desktop", "Desktop", "#3b82f6"),
            sample_dataset(),
            Some("hl-point-h".to_owned()),
            (400.0, 240.0),
        );
        use_hook(move || {
            ctx.dispatch(InteractionAction::PointerHover {
                index: 0,
                series: Some("desktop".to_owned()),
                anchor: None,
            });
        });
        rsx! {
            Chart {
                initial_dimension: (400.0, 240.0),
                orientation: BarOrientation::Horizontal,
                Svg {
                    Highlight {
                        show_line: true,
                        show_band: false,
                        category_scale: AxisCategoryScale::Point,
                    }
                }
            }
        }
    }

    let mut vdom_h = VirtualDom::new(HorizontalPointHighlightApp);
    vdom_h.rebuild_in_place();
    vdom_h.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_h = dioxus_ssr::render(&vdom_h);
    // Default padding top = 5.0 -> PointScale index 0 sits exactly at y = 5.00.
    assert!(
        html_h.contains(r#"y1="5.00""#) && html_h.contains(r#"y2="5.00""#),
        "Horizontal Point Highlight index 0 must sit at plot_y=5.00; got: {html_h}"
    );
}

#[test]
fn track4_slice2_radial_stacked_single_row_pointer_hit_returns_row0_none_series() {
    let ds = ChartDataset::from_datums(vec![
        ChartDatum::new("january")
            .with_value("mobile", 570.0)
            .with_value("desktop", 1260.0),
    ]);
    let keys = vec!["mobile".to_owned(), "desktop".to_owned()];
    let bars = chartoxus::compute_stacked_radial_bars(
        &ds,
        &keys,
        &chartcore::RadialLayoutParams {
            cx: 125.0,
            cy: 125.0,
            inner_radius: 80.0,
            outer_radius: 110.0,
            start_angle_deg: 90.0,
            end_angle_deg: -90.0,
            corner_radius: 5.0,
            ring_gap: 4.0,
            bar_category_gap: 0.0,
            max_value: None,
            stacked: true,
        },
    );
    assert_eq!(bars.len(), 2);

    let spec = PointerHitSpec::PolarRadial {
        cx: 125.0,
        cy: 125.0,
        bars: bars.clone(),
        hit_track: false,
    };

    let dummy_layout = chartcore::CartesianLayout::new(
        250.0,
        250.0,
        chartcore::Padding::new(0.0, 0.0, 0.0, 0.0),
    );

    // Hit inside segment 0 (mobile) and segment 1 (desktop) via their centroids.
    for (i, bar) in bars.iter().enumerate() {
        let hit = spec.resolve_with_series(bar.centroid.0, bar.centroid.1, &dummy_layout);
        assert!(
            matches!(hit, Some((0, None, _))),
            "stacked single-row radial segment {i} must resolve to (index=0, series=None); got: {hit:?}"
        );
    }

    // Center hole must return None.
    assert!(
        spec.resolve_with_series(125.0, 125.0, &dummy_layout)
            .is_none()
    );
}
