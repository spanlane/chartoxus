//! Root `<Chart>` primitive owning or adopting [`ChartContext`], measuring host
//! bounds via `onmounted` + `onresize`, computing nice domains and dynamic
//! margins, and handling `Escape` dismissal.

use chartcore::{
    BarOrientation, ChartConfig, ChartDataset, ChartInteractionState, InteractionAction, Padding,
    StackMode,
};
use dioxus::prelude::*;

use crate::context::{
    ChartContext, DEFAULT_INITIAL_DIMENSION, compute_cartesian_layout,
    compute_value_domain_and_ticks, next_chart_id, resolve_series_keys, sanitize_initial_dimension,
    try_use_chart,
};

/// Properties for the headless [`Chart`] root component.
#[derive(Props, Clone, PartialEq)]
pub struct ChartProps {
    /// Optional dataset synchronized into [`ChartContext`].
    ///
    /// When `None` inside an outer [`ChartContext`], the outer dataset is used.
    #[props(default)]
    pub dataset: Option<ChartDataset>,
    /// Optional series configuration synchronized into [`ChartContext`].
    ///
    /// When `None` inside an outer [`ChartContext`], the outer config is used.
    #[props(default)]
    pub config: Option<ChartConfig>,
    /// Optional deterministic chart identifier (`data-chart`).
    #[props(default, into)]
    pub id: Option<String>,
    /// When `true`, forces `<Chart>` to create and provide an isolated
    /// [`ChartContext`] instead of adopting an ancestor context.
    #[props(default)]
    pub standalone: bool,
    /// Fallback `(width, height)` in CSS pixels prior to first host layout
    /// measurement (defaults to `(320.0, 200.0)`).
    #[props(default = DEFAULT_INITIAL_DIMENSION)]
    pub initial_dimension: (f64, f64),
    /// Optional explicit per-side padding; when `None`, margins are estimated
    /// dynamically from formatted Y-axis labels.
    #[props(default)]
    pub padding: Option<Padding>,
    /// Optional minimum per-side padding floor applied via component-wise `max`
    /// whenever `padding` is `None`. Persisted across live resize events.
    #[props(default)]
    pub min_padding: Option<Padding>,
    /// Cartesian axis orientation (`Vertical` or `Horizontal`).
    #[props(default)]
    pub orientation: BarOrientation,
    /// Reverses the horizontal category axis (`right..left` instead of `left..right`)
    /// when `true` in vertical orientation.
    #[props(default)]
    pub reversed: bool,
    /// Series stacking mode (`None`, `Stacked`, `Expand`, `Diverging`).
    #[props(default)]
    pub stack_mode: StackMode,
    /// Category band padding `(padding_inner, padding_outer)` synchronized into
    /// [`ChartContext::band_padding`] (default `(0.20, 0.10)`).
    #[props(default = (0.20, 0.10))]
    pub band_padding: (f64, f64),
    /// Reserves bottom X-axis margin when `padding` is `None`.
    #[props(default = true)]
    pub show_x_axis: bool,
    /// Reserves dynamic left Y-axis margin when `padding` is `None`.
    #[props(default = true)]
    pub show_y_axis: bool,
    /// Target number of nice numeric ticks on the value axis.
    #[props(default = 5)]
    pub y_tick_count: usize,
    /// When `true`, computes an exact-length nice tick sequence of `y_tick_count`
    /// via [`chartcore::compute_exact_nice_ticks`] instead of `d3-scale`'s
    /// approximate tick count.
    #[props(default)]
    pub exact_y_ticks: bool,
    /// Whether the nice value domain is forced to include `0.0`.
    #[props(default = true)]
    pub include_zero: bool,
    /// Additional CSS classes appended to `"cx-root"`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline styles appended after base positioning rules.
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional extra HTML global attributes forwarded to the chart root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child primitives (`<Svg>`, `<PointerOverlay>`, `<KeyboardHitLayer>`, `<TooltipAnchor>`, etc.).
    #[props(default)]
    pub children: Element,
}

/// Headless root chart container primitive.
///
/// Adopts an existing ancestor [`ChartContext`] unless `standalone: true` is
/// passed, synchronizing prop changes strictly inside `use_effect` (zero
/// synchronous render-body `signal.set` calls).
#[component]
pub fn Chart(props: ChartProps) -> Element {
    let outer_ctx = if props.standalone {
        None
    } else {
        try_use_chart()
    };

    let init_dim = sanitize_initial_dimension(props.initial_dimension);
    let init_id = props.id.clone().unwrap_or_else(next_chart_id);
    let init_cfg = props.config.clone().unwrap_or_default();
    let init_ds = props.dataset.clone().unwrap_or_default();
    let init_keys = resolve_series_keys(&init_cfg, &init_ds);
    let (init_domain, init_ticks) = compute_value_domain_and_ticks(
        &init_ds,
        &init_keys,
        props.stack_mode,
        props.y_tick_count,
        props.include_zero,
        props.exact_y_ticks,
    );
    let init_labels: Vec<String> = init_ds.rows.iter().map(|r| r.label.clone()).collect();
    let init_layout = compute_cartesian_layout(
        init_dim,
        props.orientation,
        &init_ticks,
        &init_labels,
        props.show_x_axis,
        props.show_y_axis,
        props.padding,
        props.min_padding,
    );
    let init_padding = init_layout.padding;

    // Unconditional hook allocation preserves deterministic Dioxus hook order
    // regardless of whether an outer ChartContext is adopted.
    let local_id = use_signal(|| init_id);
    let local_config = use_signal(|| init_cfg);
    let local_dataset = use_signal(|| init_ds);
    let local_canvas_size = use_signal(|| init_dim);
    let local_measured = use_signal(|| false);
    let local_host_mounted = use_signal(|| false);
    let local_layout_opts = use_hook(|| {
        CopyValue::new((
            props.padding,
            props.min_padding,
            props.show_x_axis,
            props.show_y_axis,
        ))
    });
    let local_padding = use_signal(|| init_padding);
    let local_layout = use_signal(|| init_layout);
    let local_orientation = use_signal(|| props.orientation);
    let local_reversed = use_signal(|| props.reversed);
    let local_stack_mode = use_signal(|| props.stack_mode);
    let local_band_padding = use_signal(|| props.band_padding);
    let local_value_domain = use_signal(|| init_domain);
    let local_value_ticks = use_signal(|| init_ticks);
    let local_interaction = use_signal(ChartInteractionState::new);
    let local_tooltip_cursor = use_signal(|| Option::<bool>::None);
    let local_datum_anchors = use_signal(Vec::new);
    let local_sync_datum_anchors = use_hook(|| CopyValue::new(Vec::new()));
    let local_default_index = use_signal(|| Option::<usize>::None);
    let local_escape_generation = use_signal(|| 0_u64);
    let local_plot_offset = use_signal(|| (0.0_f64, 0.0_f64));
    let local_container_handle = use_hook(|| CopyValue::new(None));
    let local_plot_handle = use_hook(|| CopyValue::new(None));

    let local_ctx = ChartContext {
        id: local_id,
        config: local_config,
        dataset: local_dataset,
        canvas_size: local_canvas_size,
        measured: local_measured,
        host_mounted: local_host_mounted,
        layout_opts: local_layout_opts,
        padding: local_padding,
        layout: local_layout,
        orientation: local_orientation,
        reversed: local_reversed,
        stack_mode: local_stack_mode,
        band_padding: local_band_padding,
        value_domain: local_value_domain,
        value_ticks: local_value_ticks,
        interaction: local_interaction,
        tooltip_cursor: local_tooltip_cursor,
        datum_anchors: local_datum_anchors,
        sync_datum_anchors: local_sync_datum_anchors,
        default_index: local_default_index,
        escape_generation: local_escape_generation,
        plot_offset: local_plot_offset,
        container_handle: local_container_handle,
        plot_handle: local_plot_handle,
    };

    let adopted_outer = outer_ctx.is_some();
    let mut ctx = use_context_provider(|| outer_ctx.unwrap_or(local_ctx));

    let desired_layout_opts = (
        props.padding,
        props.min_padding,
        props.show_x_axis,
        props.show_y_axis,
    );
    if ctx
        .layout_opts
        .try_peek()
        .ok()
        .is_none_or(|cur| *cur != desired_layout_opts)
    {
        ctx.layout_opts.set(desired_layout_opts);
    }

    let prop_id = props.id.clone();
    let prop_config = props.config.clone();
    let prop_dataset = props.dataset.clone();
    let prop_layout_cfg = (
        props.padding,
        props.min_padding,
        props.orientation,
        props.reversed,
        props.stack_mode,
        props.band_padding,
    );
    let prop_axis_cfg = (
        props.show_x_axis,
        props.show_y_axis,
        props.y_tick_count,
        props.exact_y_ticks,
        props.include_zero,
    );

    use_effect(use_reactive!(
        |(
            prop_id,
            prop_config,
            prop_dataset,
            init_dim,
            prop_layout_cfg,
            prop_axis_cfg
        )| {
            let (
                prop_padding,
                prop_min_padding,
                prop_orientation,
                prop_reversed,
                prop_stack_mode,
                prop_band_padding,
            ) = prop_layout_cfg;
            let (
                prop_show_x_axis,
                prop_show_y_axis,
                prop_y_tick_count,
                prop_exact_y_ticks,
                prop_include_zero,
            ) = prop_axis_cfg;
            if let Some(ref next_id) = prop_id
                && *ctx.id.peek() != *next_id
            {
                ctx.id.set(next_id.clone());
            }
            if let Some(ref next_cfg) = prop_config
                && *ctx.config.peek() != *next_cfg
            {
                ctx.config.set(next_cfg.clone());
            }
            if let Some(ref next_ds) = prop_dataset
                && *ctx.dataset.peek() != *next_ds
            {
                ctx.dataset.set(next_ds.clone());
            }
            if !*ctx.measured.read()
                && (!adopted_outer || init_dim != DEFAULT_INITIAL_DIMENSION)
                && *ctx.canvas_size.peek() != init_dim
            {
                ctx.canvas_size.set(init_dim);
            }
            if *ctx.orientation.peek() != prop_orientation {
                ctx.orientation.set(prop_orientation);
            }
            if *ctx.reversed.peek() != prop_reversed {
                ctx.reversed.set(prop_reversed);
            }
            if *ctx.stack_mode.peek() != prop_stack_mode {
                ctx.stack_mode.set(prop_stack_mode);
            }
            if *ctx.band_padding.peek() != prop_band_padding {
                ctx.band_padding.set(prop_band_padding);
            }
            let next_layout_opts = (
                prop_padding,
                prop_min_padding,
                prop_show_x_axis,
                prop_show_y_axis,
            );
            if ctx
                .layout_opts
                .try_peek()
                .ok()
                .is_none_or(|cur| *cur != next_layout_opts)
            {
                ctx.layout_opts.set(next_layout_opts);
            }

            let active_cfg = ctx.config.read().clone();
            let active_ds = ctx.dataset.read().clone();
            let active_size = *ctx.canvas_size.read();

            let keys = resolve_series_keys(&active_cfg, &active_ds);
            let (next_domain, next_ticks) = compute_value_domain_and_ticks(
                &active_ds,
                &keys,
                prop_stack_mode,
                prop_y_tick_count,
                prop_include_zero,
                prop_exact_y_ticks,
            );
            let labels: Vec<String> = active_ds.rows.iter().map(|r| r.label.clone()).collect();
            let next_layout = compute_cartesian_layout(
                active_size,
                prop_orientation,
                &next_ticks,
                &labels,
                prop_show_x_axis,
                prop_show_y_axis,
                prop_padding,
                prop_min_padding,
            );
            let next_padding = next_layout.padding;

            if *ctx.value_domain.peek() != next_domain {
                ctx.value_domain.set(next_domain);
            }
            if *ctx.value_ticks.peek() != next_ticks {
                ctx.value_ticks.set(next_ticks);
            }
            if *ctx.padding.peek() != next_padding {
                ctx.padding.set(next_padding);
            }
            if *ctx.layout.peek() != next_layout {
                ctx.layout.set(next_layout);
            }

            ctx.dispatch(InteractionAction::ClampToLen(active_ds.len()));
        }
    ));

    let chart_id = ctx.id.read().clone();
    let root_class = match props.class.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("cx-root {extra}"),
        _ => "cx-root".to_owned(),
    };
    let base_style = if adopted_outer {
        "position: relative; width: 100%; height: 100%; min-height: 0; flex: 1 1 0%;"
    } else {
        "position: relative; width: 100%; height: 100%; min-height: 0;"
    };
    let root_style = match props.style.as_deref() {
        Some(extra) if !extra.trim().is_empty() => format!("{base_style} {extra}"),
        _ => base_style.to_owned(),
    };

    rsx! {
        div {
            "data-chart-root": "",
            "data-chart": "{chart_id}",
            class: "{root_class}",
            style: "{root_style}",
            onmounted: move |evt: MountedEvent| {
                let mounted = evt.data();
                if !ctx.host_mounted.try_peek().ok().is_some_and(|v| *v) {
                    let _ = ctx.host_mounted.try_write().map(|mut slot| *slot = true);
                }
                ctx.plot_handle.set(Some(mounted.clone()));
                ctx.measure_canvas(mounted);
                ctx.sync_plot_offset();
            },
            onresize: move |evt: ResizeEvent| {
                let size = evt
                    .data()
                    .get_border_box_size()
                    .or_else(|_| evt.data().get_content_box_size());
                if let Ok(box_size) = size {
                    ctx.set_canvas_size(box_size.width, box_size.height);
                    ctx.sync_plot_offset();
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    ctx.dispatch(InteractionAction::Escape);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
