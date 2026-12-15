use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use chartoxus::chartcore::{
    ActiveAnchor, BarOrientation, ChartConfig, ChartDataset, ChartDatum, InteractionAction,
};
use chartoxus::{Chart, ChartContext, Svg, provide_chart_context, use_chart};
use dioxus::prelude::*;

fn sample_dataset() -> ChartDataset {
    ChartDataset::from_datums(vec![
        ChartDatum::new("Jan")
            .with_value("desktop", 186.0)
            .with_value("mobile", 80.0),
        ChartDatum::new("Feb")
            .with_value("desktop", 305.0)
            .with_value("mobile", 200.0),
        ChartDatum::new("Mar")
            .with_value("desktop", 237.0)
            .with_value("mobile", 120.0),
    ])
}

fn sample_config() -> ChartConfig {
    ChartConfig::new()
        .with_series("desktop", "Desktop", "var(--chart-1)")
        .with_series("mobile", "Mobile", "var(--chart-2)")
}

/// Defect #4: Mounting `<Chart>` and mutating reactive props must synchronize
/// through effects cleanly without synchronous render-body `signal.set` storms
/// or runaway re-render loops.
#[test]
fn chart_mounts_and_updates_without_render_loop() {
    use std::cell::RefCell;
    use std::rc::Rc;

    type ScaleSlot = Rc<RefCell<Option<Signal<f64>>>>;
    type HarnessInit = (Arc<AtomicUsize>, Arc<AtomicUsize>, ScaleSlot);

    let host_renders = Arc::new(AtomicUsize::new(0));
    let observer_renders = Arc::new(AtomicUsize::new(0));
    let scale_handle: ScaleSlot = Rc::new(RefCell::new(None));

    let host_for_app = Arc::clone(&host_renders);
    let obs_for_app = Arc::clone(&observer_renders);
    let scale_for_app = Rc::clone(&scale_handle);

    #[derive(Props, Clone)]
    struct ObserverProps {
        counter: Arc<AtomicUsize>,
    }
    impl PartialEq for ObserverProps {
        fn eq(&self, other: &Self) -> bool {
            Arc::ptr_eq(&self.counter, &other.counter)
        }
    }

    #[component]
    fn InnerObserver(props: ObserverProps) -> Element {
        props.counter.fetch_add(1, Ordering::SeqCst);
        let ctx = use_chart();
        let (min_v, max_v) = *ctx.value_domain.read();
        let len = ctx.dataset.read().len();
        rsx! {
            div { "data-domain": "{min_v}:{max_v}", "data-len": "{len}" }
        }
    }

    let mut vdom = VirtualDom::new_with_props(
        move |(host_ctr, obs_ctr, slot): HarnessInit| {
            host_ctr.fetch_add(1, Ordering::SeqCst);
            let scale = use_signal(|| 1.0_f64);
            *slot.borrow_mut() = Some(scale);
            let factor = *scale.read();
            let ds = ChartDataset::from_datums(vec![
                ChartDatum::new("Jan").with_value("desktop", 100.0 * factor),
                ChartDatum::new("Feb").with_value("desktop", 200.0 * factor),
            ]);
            rsx! {
                Chart {
                    dataset: Some(ds),
                    config: Some(sample_config()),
                    initial_dimension: (400.0, 240.0),
                    Svg {
                        InnerObserver { counter: obs_ctr }
                    }
                }
            }
        },
        (host_for_app, obs_for_app, scale_for_app),
    );

    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html_initial = dioxus_ssr::render(&vdom);
    assert!(
        html_initial.contains(r#"viewBox="0 0 400 240""#)
            || html_initial.contains(r#"view_box="0 0 400 240""#)
            || html_initial.contains("0 0 400 240"),
        "expected initial_dimension viewBox in rendered SVG, got: {html_initial}"
    );
    assert!(
        html_initial.contains(r#"data-domain="0:200""#),
        "expected initial domain 0:200, got: {html_initial}"
    );
    assert_eq!(
        host_renders.load(Ordering::SeqCst),
        1,
        "initial mount should render host once"
    );

    // Mutate reactive signal prop inside runtime scope and drive immediate renders.
    let scale_sig = scale_handle
        .borrow()
        .expect("scale signal captured on mount");
    vdom.in_runtime(|| {
        let mut sig = scale_sig;
        sig.set(2.0);
    });
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);

    let html_updated = dioxus_ssr::render(&vdom);
    assert!(
        html_updated.contains(r#"data-domain="0:400""#),
        "expected reactive dataset update to recompute domain to 0:400, got: {html_updated}"
    );
    let host_after_update = host_renders.load(Ordering::SeqCst);
    let obs_after_update = observer_renders.load(Ordering::SeqCst);
    assert_eq!(
        host_after_update, 2,
        "single signal mutation must render host exactly once more (total 2), got {host_after_update}"
    );
    assert!(
        obs_after_update <= 4,
        "observer renders must stay strictly bounded without loops, got {obs_after_update}"
    );

    // Settled VirtualDom must not keep re-rendering on subsequent passes.
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    assert_eq!(
        observer_renders.load(Ordering::SeqCst),
        obs_after_update,
        "no additional renders should occur once prop update settles"
    );
}

/// Sibling-container composability: nested `<Chart>` adopts an outer
/// `provide_chart_context` by default so sibling tooltip/legend consumers
/// observe the exact same dataset and interaction state.
#[test]
fn nested_chart_adopts_outer_context_for_sibling_consumers() {
    #[component]
    fn SiblingConsumer() -> Element {
        let ctx = use_chart();
        let active = ctx.active_index();
        let count = ctx.dataset.read().len();
        let keys = ctx.series_keys().join(",");
        rsx! {
            div {
                "data-sibling-active": "{active:?}",
                "data-sibling-count": "{count}",
                "data-sibling-keys": "{keys}",
            }
        }
    }

    #[component]
    fn InnerProbe() -> Element {
        let ctx = use_chart();
        let grad = ctx.gradient_id("desktop", 0);
        let scale = ctx.linear_value_scale();
        let band = ctx.category_band_scale(0.2, 0.1);
        let point = ctx.category_point_scale(0.1);
        let mapped = scale.map(0.0);
        let band_len = band.len();
        let point_len = point.len();
        rsx! {
            div {
                "data-grad-id": "{grad}",
                "data-scale-zero": "{mapped:.1}",
                "data-band-len": "{band_len}",
                "data-point-len": "{point_len}",
            }
        }
    }

    #[component]
    fn App() -> Element {
        let mut outer: ChartContext = provide_chart_context(
            sample_config(),
            sample_dataset(),
            Some("outer-demo".to_owned()),
            (500.0, 300.0),
        );
        // Dispatch interaction on the outer context once during setup via use_hook.
        use_hook(move || {
            outer.dispatch(InteractionAction::ProgrammaticShow {
                index: Some(1),
                series: Some("desktop".to_owned()),
                anchor: Some(ActiveAnchor::new(200.0, 120.0)),
            });
        });

        rsx! {
            div {
                Chart {
                    orientation: BarOrientation::Vertical,
                    InnerProbe {}
                }
                SiblingConsumer {}
            }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    assert!(
        html.contains(r#"data-chart="outer-demo""#),
        "nested <Chart> must inherit outer ChartContext id; got: {html}"
    );
    assert!(
        html.contains(r#"data-sibling-active="Some(1)""#),
        "sibling consumer must observe shared active_index; got: {html}"
    );
    assert!(
        html.contains(r#"data-sibling-count="3""#),
        "sibling consumer must observe shared dataset length; got: {html}"
    );
    assert!(
        html.contains(r#"data-sibling-keys="desktop,mobile""#),
        "series_keys must preserve ChartConfig insertion order; got: {html}"
    );
    assert!(
        html.contains(r#"data-grad-id="cx-grad-outer-demo-desktop-0""#),
        "gradient_id must scope by chart id and series key; got: {html}"
    );
    assert!(
        html.contains(r#"data-band-len="3""#) && html.contains(r#"data-point-len="3""#),
        "band and point scales must cover all 3 categories; got: {html}"
    );
}

/// Passing `standalone: true` isolates `<Chart>` from an ancestor `ChartContext`.
#[test]
fn standalone_chart_isolates_from_outer_context() {
    #[component]
    fn App() -> Element {
        let _outer = provide_chart_context(
            sample_config(),
            sample_dataset(),
            Some("outer-id".to_owned()),
            (500.0, 300.0),
        );

        rsx! {
            Chart {
                standalone: true,
                id: Some("isolated-id".to_owned()),
                dataset: Some(ChartDataset::from_datums(vec![
                    ChartDatum::new("Q1").with_value("rev", 42.0),
                ])),
                Svg {}
            }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    assert!(
        html.contains(r#"data-chart="isolated-id""#),
        "standalone <Chart> must use its own isolated context id; got: {html}"
    );
    assert!(
        !html.contains(r#"data-chart="outer-id""#),
        "standalone <Chart> must not inherit outer context id; got: {html}"
    );
}

/// `ChartContext::datum_anchors` is populated inside `PointerOverlay`'s `use_effect`
/// and `set_default_index` updates `default_index` idempotently.
#[test]
fn datum_anchors_and_default_index_lifecycle() {
    use chartoxus::{PointerHitSpec, PointerOverlay};

    #[component]
    fn Probe() -> Element {
        let ctx = use_chart();
        let count = ctx.datum_anchors.read().len();
        let def = *ctx.default_index.read();
        rsx! {
            div {
                "data-anchors-len": "{count}",
                "data-default-idx": "{def:?}",
            }
        }
    }

    #[component]
    fn App() -> Element {
        let mut ctx = provide_chart_context(
            sample_config(),
            sample_dataset(),
            Some("anchors-demo".to_owned()),
            (400.0, 240.0),
        );
        use_hook(move || {
            ctx.set_default_index(Some(1));
        });

        let spec = PointerHitSpec::CartesianBand {
            centers: vec![60.0, 180.0, 300.0],
            anchors: vec![(60.0, 80.0), (180.0, 50.0), (300.0, 95.0)],
        };

        rsx! {
            Chart {
                PointerOverlay { spec }
                Probe {}
            }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&vdom);

    assert!(
        html.contains(r#"data-anchors-len="3""#),
        "PointerOverlay must sync 3 datum_anchors inside use_effect; got: {html}"
    );
    assert!(
        html.contains(r#"data-default-idx="Some(1)""#),
        "set_default_index must publish Some(1); got: {html}"
    );
}

/// `ChartContext::set_canvas_size` synchronously recomputes `layout` and `padding`
/// alongside `canvas_size` and `measured = true` without waiting for a second
/// `use_effect` pass.
#[test]
fn set_canvas_size_synchronously_updates_layout_and_padding() {
    use std::cell::RefCell;
    use std::rc::Rc;

    type CtxSlot = Rc<RefCell<Option<ChartContext>>>;

    let ctx_slot: CtxSlot = Rc::new(RefCell::new(None));
    let ctx_for_app = Rc::clone(&ctx_slot);

    let mut vdom = VirtualDom::new_with_props(
        move |slot: CtxSlot| {
            let ctx = provide_chart_context(
                sample_config(),
                sample_dataset(),
                Some("sync-resize".to_owned()),
                (320.0, 200.0),
            );
            *slot.borrow_mut() = Some(ctx);
            rsx! {
                Chart {
                    Svg {}
                }
            }
        },
        ctx_for_app,
    );

    vdom.rebuild_in_place();
    vdom.render_immediate(&mut dioxus::core::NoOpMutations);

    let mut ctx = ctx_slot
        .borrow()
        .expect("ChartContext captured during mount");

    vdom.in_runtime(|| {
        let before_layout = *ctx.layout.peek();
        assert_eq!(before_layout.width, 320.0);
        assert_eq!(before_layout.height, 200.0);
        assert!(!*ctx.measured.peek());

        // Call set_canvas_size without running any effect pass afterwards.
        ctx.set_canvas_size(640.0, 360.0);

        let after_size = *ctx.canvas_size.peek();
        let after_layout = *ctx.layout.peek();
        let after_padding = *ctx.padding.peek();
        assert_eq!(after_size, (640.0, 360.0));
        assert!(*ctx.measured.peek());
        assert_eq!(after_layout.width, 640.0);
        assert_eq!(after_layout.height, 360.0);
        assert_eq!(after_padding, after_layout.padding);
        assert!(
            after_layout.plot_width > before_layout.plot_width,
            "layout.plot_width must expand synchronously inside set_canvas_size"
        );
    });
}
