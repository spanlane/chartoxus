//! Non-generic reactive [`ChartContext`] shared by `<Chart>`, SVG marks,
//! overlays, tooltips, and legends.

use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use chartcore::{
    ActiveAnchor, BandScale, BarOrientation, CartesianLayout, ChartConfig, ChartDataset,
    ChartInteractionState, InteractionAction, LinearScale, Padding, PointScale, StackMode,
    compute_exact_nice_ticks, compute_nice_domain_ticks, compute_stack, format_chart_number,
    sanitize_css_ident,
};
use dioxus::prelude::*;

/// Default initial canvas dimensions `(width, height)` in CSS pixels prior to
/// first host layout measurement.
pub const DEFAULT_INITIAL_DIMENSION: (f64, f64) = (320.0, 200.0);

static NEXT_CHART_ID: AtomicUsize = AtomicUsize::new(1);

/// Generates a unique chart identifier (`"cx-{n}"`).
#[must_use]
pub fn next_chart_id() -> String {
    format!("cx-{}", NEXT_CHART_ID.fetch_add(1, Ordering::Relaxed))
}

/// Sanitizes an `(width, height)` pair, falling back to
/// [`DEFAULT_INITIAL_DIMENSION`] when either side is non-finite or `<= 0.0`.
#[must_use]
pub(crate) fn sanitize_initial_dimension(dim: (f64, f64)) -> (f64, f64) {
    let (w, h) = dim;
    let width = if w.is_finite() && w > 0.0 {
        w
    } else {
        DEFAULT_INITIAL_DIMENSION.0
    };
    let height = if h.is_finite() && h > 0.0 {
        h
    } else {
        DEFAULT_INITIAL_DIMENSION.1
    };
    (width, height)
}

/// Resolves a polar `(dataset, value_key)` pair for pie/radial charts.
///
/// When `explicit_key` is provided (non-empty), uses it verbatim. Otherwise,
/// if all non-empty rows share the first discovered series key, uses that key
/// directly; if rows carry per-row distinct series keys (e.g.,
/// `ChartDatum::new("Chrome").with_value("chrome", 275.0)`), projects each
/// row's first finite value onto an internal `"__polar_value"` key so every
/// slice/ring computes cleanly.
#[must_use]
pub(crate) fn resolve_polar_dataset(
    dataset: &ChartDataset,
    explicit_key: Option<&str>,
    fallback_keys: &[String],
) -> (ChartDataset, String) {
    if let Some(key) = explicit_key.filter(|k| !k.trim().is_empty()) {
        return (dataset.clone(), key.to_owned());
    }
    let first_key = dataset
        .series_keys()
        .into_iter()
        .next()
        .or_else(|| fallback_keys.first().cloned())
        .unwrap_or_else(|| "value".to_owned());

    let non_empty_rows = dataset.rows.iter().filter(|r| !r.values.is_empty()).count();
    let rows_with_first = dataset
        .rows
        .iter()
        .filter(|r| r.try_value_for(&first_key).is_some())
        .count();

    if non_empty_rows == 0 || rows_with_first == non_empty_rows {
        return (dataset.clone(), first_key);
    }

    let projected_rows = dataset
        .rows
        .iter()
        .map(|row| {
            let mut copy = row.clone();
            if let Some((_, val)) = row.values.iter().find(|(_, v)| v.is_finite()) {
                copy.values.push(("__polar_value".to_owned(), *val));
            }
            copy
        })
        .collect();
    (
        ChartDataset::from_datums(projected_rows),
        "__polar_value".to_owned(),
    )
}

/// Resolves ordered series keys preferring `config` when non-empty and falling
/// back to `dataset`.
#[must_use]
pub(crate) fn resolve_series_keys(config: &ChartConfig, dataset: &ChartDataset) -> Vec<String> {
    if !config.is_empty() {
        config.series_keys()
    } else {
        dataset.series_keys()
    }
}

/// Computes the nice value domain `(min, max)` and tick values for a dataset,
/// honoring negative/diverging ranges and `StackMode`.
#[must_use]
pub(crate) fn compute_value_domain_and_ticks(
    dataset: &ChartDataset,
    series_keys: &[String],
    stack_mode: StackMode,
    tick_count: usize,
    include_zero: bool,
    exact_y_ticks: bool,
) -> ((f64, f64), Vec<f64>) {
    let effective_ticks = tick_count.max(2);

    if stack_mode == StackMode::Expand {
        let ticks = if exact_y_ticks {
            compute_exact_nice_ticks(0.0, 1.0, effective_ticks)
        } else {
            compute_nice_domain_ticks(0.0, 1.0, effective_ticks)
        };
        return ((0.0, 1.0), ticks);
    }

    let (mut min_v, mut max_v) = match stack_mode {
        StackMode::Stacked | StackMode::Diverging => {
            if series_keys.is_empty() || dataset.is_empty() {
                (0.0, 0.0)
            } else {
                compute_stack(dataset, series_keys, stack_mode).y_extent()
            }
        }
        StackMode::None | StackMode::Expand => {
            let key_refs: Vec<&str> = series_keys.iter().map(String::as_str).collect();
            dataset.y_extent(&key_refs).unwrap_or((0.0, 0.0))
        }
    };

    if !min_v.is_finite() {
        min_v = 0.0;
    }
    if !max_v.is_finite() {
        max_v = 0.0;
    }

    if include_zero {
        min_v = min_v.min(0.0);
        max_v = max_v.max(0.0);
    }

    if (max_v - min_v).abs() < f64::EPSILON {
        if min_v > 0.0 {
            min_v = 0.0;
        } else if max_v < 0.0 {
            max_v = 0.0;
        } else {
            min_v = 0.0;
            max_v = 1.0;
        }
    }

    if exact_y_ticks {
        let ticks = compute_exact_nice_ticks(min_v, max_v, effective_ticks);
        if let (Some(&first), Some(&last)) = (ticks.first(), ticks.last())
            && first < last
        {
            return ((first, last), ticks);
        }
    }

    let nice_scale = LinearScale::new((min_v, max_v), (0.0, 1.0)).nice(effective_ticks);
    let domain = nice_scale.domain();
    let ticks = nice_scale.ticks(effective_ticks);
    (domain, ticks)
}

/// Computes the [`CartesianLayout`] for the given canvas size, orientation,
/// ticks, category labels, axis flags, optional explicit padding, and optional
/// minimum per-side padding floor.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_cartesian_layout(
    canvas_size: (f64, f64),
    orientation: BarOrientation,
    value_ticks: &[f64],
    category_labels: &[String],
    show_x_axis: bool,
    show_y_axis: bool,
    explicit_padding: Option<Padding>,
    min_padding: Option<Padding>,
) -> CartesianLayout {
    let (width, height) = canvas_size;
    if let Some(pad) = explicit_padding {
        return CartesianLayout::new(width, height, pad);
    }

    let y_labels: Vec<String> = match orientation {
        BarOrientation::Vertical => value_ticks
            .iter()
            .map(|&v| format_chart_number(v))
            .collect(),
        BarOrientation::Horizontal => category_labels.to_vec(),
    };

    let layout = CartesianLayout::estimate_from_y_labels(
        width,
        height,
        &y_labels,
        show_x_axis,
        show_y_axis,
        None,
    );
    if let Some(min_pad) = min_padding {
        let pad = Padding::new(
            layout.padding.top.max(min_pad.top),
            layout.padding.right.max(min_pad.right),
            layout.padding.bottom.max(min_pad.bottom),
            layout.padding.left.max(min_pad.left),
        );
        return CartesianLayout::new(width, height, pad);
    }
    layout
}

/// Non-generic reactive chart state provided via Dioxus context and consumed by
/// `<Chart>`, SVG marks, overlays, tooltips, and legends.
///
/// All interaction and tooltip coordinates live strictly in CSS pixel space
/// (zero legacy percentage-mode state).
#[derive(Clone, Copy, PartialEq)]
pub struct ChartContext {
    /// Unique chart instance identifier (default `"cx-{n}"`).
    pub id: Signal<String>,
    /// Insertion-ordered series configuration.
    pub config: Signal<ChartConfig>,
    /// Canonical type-erased chart dataset.
    pub dataset: Signal<ChartDataset>,
    /// Measured (or initial fallback) canvas dimensions `(width, height)` in CSS pixels.
    pub canvas_size: Signal<(f64, f64)>,
    /// Whether the host box has been measured via `onmounted` or `onresize`.
    pub measured: Signal<bool>,
    /// Whether the `<Chart>` root element has fired `onmounted` on a live host.
    pub(crate) host_mounted: Signal<bool>,
    /// Non-reactive snapshot of `(explicit_padding, min_padding, show_x_axis, show_y_axis)`
    /// used by [`Self::set_canvas_size`] to recompute `padding` and `layout`
    /// synchronously in a single VDOM update.
    pub(crate) layout_opts: CopyValue<(Option<Padding>, Option<Padding>, bool, bool)>,
    /// Active per-side padding around the inner plot area.
    pub padding: Signal<Padding>,
    /// Computed cartesian plot layout in CSS pixels.
    pub layout: Signal<CartesianLayout>,
    /// Bar / cartesian axis orientation (`Vertical` or `Horizontal`).
    pub orientation: Signal<BarOrientation>,
    /// Reverses the horizontal category axis (`right..left` instead of `left..right`)
    /// when `true` in vertical orientation.
    pub reversed: Signal<bool>,
    /// Series stacking mode (`None`, `Stacked`, `Expand`, `Diverging`).
    pub stack_mode: Signal<StackMode>,
    /// Active category band padding `(padding_inner, padding_outer)` shared by
    /// `<Bars>`, `<Axis>`, `<Grid>`, and `<Highlight>` (default `(0.20, 0.10)`).
    pub band_padding: Signal<(f64, f64)>,
    /// Resolved nice numeric value domain `(min, max)`.
    pub value_domain: Signal<(f64, f64)>,
    /// Resolved nice numeric value ticks.
    pub value_ticks: Signal<Vec<f64>>,
    /// Pure hover-vs-click-pin interaction state.
    pub interaction: Signal<ChartInteractionState>,
    /// Optional tooltip-registered cursor visibility preference (`Some(true)`
    /// requests cursor highlight, `Some(false)` suppresses it, `None` defers
    /// to the chart's own `show_cursor` prop).
    pub tooltip_cursor: Signal<Option<bool>>,
    /// Per-datum pixel-space anchors published by [`PointerOverlay`](crate::primitives::PointerOverlay)
    /// for `default_index` tooltips on Frame 1.
    pub datum_anchors: Signal<Vec<Option<ActiveAnchor>>>,
    /// Non-reactive synchronous mirror of `datum_anchors` updated during
    /// `PointerOverlay` render so sibling `<TooltipAnchor default_index>` resolves
    /// exact anchors on Frame 1 (including SSR without `use_effect`).
    pub(crate) sync_datum_anchors: CopyValue<Vec<Option<ActiveAnchor>>>,
    /// Optional default datum index registered by a tooltip for Frame 1 display.
    pub default_index: Signal<Option<usize>>,
    /// Monotonic counter incremented when [`InteractionAction::Escape`] is dispatched
    /// so `TooltipAnchor` can dismiss `default_index` even when no hover/pin was active.
    pub(crate) escape_generation: Signal<u64>,
    /// Measured `(offset_x, offset_y)` of the inner plot root relative to an
    /// outer container (e.g., accounting for a top legend).
    pub plot_offset: Signal<(f64, f64)>,
    /// Optional mounted handle for an outer container wrapper.
    pub container_handle: CopyValue<Option<Rc<MountedData>>>,
    /// Optional mounted handle for the inner `<Chart>` plot root.
    pub plot_handle: CopyValue<Option<Rc<MountedData>>>,
}

impl ChartContext {
    /// Dispatches an [`InteractionAction`] into the pure interaction reducer,
    /// updating [`Self::interaction`] only when the state changes.
    ///
    /// Returns `true` if the interaction state changed.
    pub fn dispatch(&mut self, action: InteractionAction) -> bool {
        let is_escape = matches!(action, InteractionAction::Escape);
        let current = self.interaction.peek().clone();
        let was_inactive = !current.has_active();
        let mut next = current;
        let changed = next.reduce(action);
        if changed {
            let now_active = next.has_active();
            self.interaction.set(next);
            if was_inactive && now_active {
                self.sync_plot_offset();
            }
        }
        if is_escape {
            let next_gen = self
                .escape_generation
                .try_peek()
                .ok()
                .map_or(1, |v| v.wrapping_add(1));
            let _ = self
                .escape_generation
                .try_write()
                .map(|mut slot| *slot = next_gen);
        }
        changed
    }

    /// Returns the effective active datum index (hover takes precedence over pin,
    /// returning `None` when suppressed).
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        self.interaction.read().active_index()
    }

    /// Returns the effective active series key (hover takes precedence over pin,
    /// returning `None` when suppressed).
    #[must_use]
    pub fn active_series(&self) -> Option<String> {
        self.interaction.read().active_series().map(str::to_owned)
    }

    /// Returns the effective active pixel-space anchor, if any.
    #[must_use]
    pub fn active_anchor(&self) -> Option<ActiveAnchor> {
        self.interaction.read().active_anchor()
    }

    /// Returns `true` if either a datum or a series is pinned.
    #[must_use]
    pub fn is_pinned(&self) -> bool {
        self.interaction.read().is_pinned()
    }

    /// Returns `true` if there is an active datum or series (and not suppressed).
    #[must_use]
    pub fn has_active(&self) -> bool {
        self.interaction.read().has_active()
    }

    /// Clears all hovered and pinned interaction state.
    pub fn clear_active(&mut self) {
        self.dispatch(InteractionAction::ClearAll);
    }

    /// Registers or clears a consumer tooltip's cursor visibility preference.
    ///
    /// - `Some(true)`: tooltip requests a chart cursor highlight.
    /// - `Some(false)`: tooltip explicitly disables the chart cursor highlight.
    /// - `None`: clears the registration so the chart falls back to its own `show_cursor` prop.
    pub fn set_tooltip_cursor(&mut self, cursor: Option<bool>) {
        let current = self.tooltip_cursor.try_peek().ok().map(|v| *v);
        if current != Some(cursor) {
            let _ = self
                .tooltip_cursor
                .try_write()
                .map(|mut slot| *slot = cursor);
        }
    }

    /// Returns the registered tooltip cursor visibility preference, if any.
    #[must_use]
    pub fn tooltip_cursor(&self) -> Option<bool> {
        *self.tooltip_cursor.read()
    }

    /// Registers or clears a consumer tooltip's default datum index for Frame 1 display.
    pub fn set_default_index(&mut self, idx: Option<usize>) {
        let current = self.default_index.try_peek().ok().map(|v| *v);
        if current != Some(idx) {
            let _ = self.default_index.try_write().map(|mut slot| *slot = idx);
        }
    }

    /// Returns ordered series keys from [`Self::config`] when non-empty,
    /// otherwise from [`Self::dataset`].
    #[must_use]
    pub fn series_keys(&self) -> Vec<String> {
        let cfg = self.config.read();
        if !cfg.is_empty() {
            cfg.series_keys()
        } else {
            self.dataset.read().series_keys()
        }
    }

    /// Returns category display labels for every row in [`Self::dataset`].
    #[must_use]
    pub fn category_labels(&self) -> Vec<String> {
        self.dataset
            .read()
            .rows
            .iter()
            .map(|row| row.label.clone())
            .collect()
    }

    /// Builds a [`LinearScale`] mapping [`Self::value_domain`] into the inner
    /// plot value axis range (`bottom..top` for vertical, `left..right` for
    /// horizontal orientation).
    #[must_use]
    pub fn linear_value_scale(&self) -> LinearScale {
        let domain = *self.value_domain.read();
        let layout = *self.layout.read();
        let range = match *self.orientation.read() {
            BarOrientation::Vertical => (layout.plot_y + layout.plot_height, layout.plot_y),
            BarOrientation::Horizontal => (layout.plot_x, layout.plot_x + layout.plot_width),
        };
        LinearScale::new(domain, range)
    }

    /// Builds a [`BandScale`] mapping [`Self::category_labels`] across the
    /// category axis range (`left..right` or reversed `right..left` for
    /// vertical, `top..bottom` for horizontal orientation).
    #[must_use]
    pub fn category_band_scale(&self, padding_inner: f64, padding_outer: f64) -> BandScale {
        let labels = self.category_labels();
        let layout = *self.layout.read();
        let reversed = *self.reversed.read();
        let range = match *self.orientation.read() {
            BarOrientation::Vertical => {
                if reversed {
                    (layout.plot_x + layout.plot_width, layout.plot_x)
                } else {
                    (layout.plot_x, layout.plot_x + layout.plot_width)
                }
            }
            BarOrientation::Horizontal => (layout.plot_y, layout.plot_y + layout.plot_height),
        };
        BandScale::new(labels, range)
            .with_padding_inner(padding_inner)
            .with_padding_outer(padding_outer)
    }

    /// Builds a [`PointScale`] mapping [`Self::category_labels`] across the
    /// category axis range (`left..right` or reversed `right..left` for
    /// vertical, `top..bottom` for horizontal orientation).
    #[must_use]
    pub fn category_point_scale(&self, padding_outer: f64) -> PointScale {
        let labels = self.category_labels();
        let layout = *self.layout.read();
        let reversed = *self.reversed.read();
        let range = match *self.orientation.read() {
            BarOrientation::Vertical => {
                if reversed {
                    (layout.plot_x + layout.plot_width, layout.plot_x)
                } else {
                    (layout.plot_x, layout.plot_x + layout.plot_width)
                }
            }
            BarOrientation::Horizontal => (layout.plot_y, layout.plot_y + layout.plot_height),
        };
        PointScale::new(labels, range).with_padding(padding_outer)
    }

    /// Returns a chart-scoped SVG `<linearGradient>` ID for `series_key` and
    /// `series_idx` (`"cx-grad-{chart_id}-{series_key}-{series_idx}"`).
    #[must_use]
    pub fn gradient_id(&self, series_key: &str, series_idx: usize) -> String {
        let chart_id = sanitize_css_ident(&self.id.read());
        let clean_key = sanitize_css_ident(series_key);
        format!("cx-grad-{chart_id}-{clean_key}-{series_idx}")
    }

    /// Returns `true` when live-host SVG/tooltip rendering should defer until
    /// initial host measurement completes (`measured == true`).
    ///
    /// Headless `dioxus-ssr` unit tests (`!wasm32`, no `Document` context, and
    /// `host_mounted == false`) return `false` so `<svg>` and default tooltips
    /// render immediately.
    #[must_use]
    pub(crate) fn should_defer_live_render(&self, has_live_document: bool) -> bool {
        !*self.measured.read()
            && (cfg!(target_arch = "wasm32") || has_live_document || *self.host_mounted.read())
    }

    /// Updates [`Self::canvas_size`] when `width` and `height` are finite,
    /// strictly positive, and differ from the current size by at least `0.5px`,
    /// synchronously recomputes [`Self::padding`] and [`Self::layout`], and
    /// marks [`Self::measured`] as `true`.
    pub fn set_canvas_size(&mut self, width: f64, height: f64) {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return;
        }
        let current = self.canvas_size.try_peek().ok().map(|v| *v);
        if let Some((cur_w, cur_h)) = current
            && ((cur_w - width).abs() >= 0.5 || (cur_h - height).abs() >= 0.5)
        {
            let _ = self
                .canvas_size
                .try_write()
                .map(|mut slot| *slot = (width, height));
        }
        if let (Ok(orient), Ok(ticks), Ok(ds), Ok(opts)) = (
            self.orientation.try_peek(),
            self.value_ticks.try_peek(),
            self.dataset.try_peek(),
            self.layout_opts.try_peek(),
        ) {
            let (explicit_padding, min_padding, show_x_axis, show_y_axis) = *opts;
            let labels: Vec<String> = ds.rows.iter().map(|r| r.label.clone()).collect();
            let next_layout = compute_cartesian_layout(
                (width, height),
                *orient,
                &ticks,
                &labels,
                show_x_axis,
                show_y_axis,
                explicit_padding,
                min_padding,
            );
            let next_padding = next_layout.padding;
            if self
                .padding
                .try_peek()
                .ok()
                .is_some_and(|cur| *cur != next_padding)
            {
                let _ = self
                    .padding
                    .try_write()
                    .map(|mut slot| *slot = next_padding);
            }
            if self
                .layout
                .try_peek()
                .ok()
                .is_some_and(|cur| *cur != next_layout)
            {
                let _ = self
                    .layout
                    .try_write()
                    .map(|mut slot| *slot = next_layout);
            }
        }
        let is_measured = self.measured.try_peek().ok().is_some_and(|v| *v);
        if !is_measured {
            let _ = self.measured.try_write().map(|mut slot| *slot = true);
        }
    }

    /// Updates [`Self::plot_offset`] when `(offset_x, offset_y)` is finite and
    /// differs from the current offset by at least `0.5px`.
    pub fn set_plot_offset(&mut self, offset_x: f64, offset_y: f64) {
        if !offset_x.is_finite() || !offset_y.is_finite() {
            return;
        }
        let ox = offset_x.max(0.0);
        let oy = offset_y.max(0.0);
        let current = self.plot_offset.try_peek().ok().map(|v| *v);
        if let Some((cur_x, cur_y)) = current
            && ((cur_x - ox).abs() >= 0.5 || (cur_y - oy).abs() >= 0.5)
        {
            let _ = self.plot_offset.try_write().map(|mut slot| *slot = (ox, oy));
        }
    }

    /// Asynchronously measures `mounted`'s client rect and updates
    /// [`Self::canvas_size`] and [`Self::measured`] when finite and `> 0.0`.
    pub fn measure_canvas(&self, mounted: Rc<MountedData>) {
        let mut this = *self;
        spawn(async move {
            if let Ok(rect) = mounted.get_client_rect().await {
                let width = rect.width();
                let height = rect.height();
                if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
                    this.set_canvas_size(width, height);
                }
            }
        });
    }

    /// Asynchronously synchronizes [`Self::plot_offset`] by comparing the live
    /// client rects of [`Self::plot_handle`] and [`Self::container_handle`].
    pub fn sync_plot_offset(&self) {
        let container_h = self
            .container_handle
            .try_peek()
            .ok()
            .and_then(|guard| guard.clone());
        let plot_h = self
            .plot_handle
            .try_peek()
            .ok()
            .and_then(|guard| guard.clone());
        let (Some(ch), Some(ph)) = (container_h, plot_h) else {
            return;
        };
        let mut this = *self;
        spawn(async move {
            if let (Ok(c_rect), Ok(p_rect)) =
                (ch.get_client_rect().await, ph.get_client_rect().await)
            {
                let dx = p_rect.origin.x - c_rect.origin.x;
                let dy = p_rect.origin.y - c_rect.origin.y;
                this.set_plot_offset(dx, dy);
            }
        });
    }
}

/// Allocates and provides a new [`ChartContext`] in the current Dioxus
/// component scope.
///
/// This is intended for outer container components (such as `ChartContainer`
/// with sibling tooltips and legends) as well as standalone `<Chart>` roots.
#[must_use]
pub fn provide_chart_context(
    config: ChartConfig,
    dataset: ChartDataset,
    id: Option<String>,
    initial_dimension: (f64, f64),
) -> ChartContext {
    let dim = sanitize_initial_dimension(initial_dimension);
    let initial_id = id.unwrap_or_else(next_chart_id);
    let series_keys = resolve_series_keys(&config, &dataset);
    let (init_domain, init_ticks) =
        compute_value_domain_and_ticks(&dataset, &series_keys, StackMode::None, 5, true, false);
    let init_labels: Vec<String> = dataset.rows.iter().map(|r| r.label.clone()).collect();
    let init_layout = compute_cartesian_layout(
        dim,
        BarOrientation::Vertical,
        &init_ticks,
        &init_labels,
        true,
        true,
        None,
        None,
    );
    let init_padding = init_layout.padding;

    let id_sig = use_signal(|| initial_id);
    let config_sig = use_signal(|| config);
    let dataset_sig = use_signal(|| dataset);
    let canvas_size = use_signal(|| dim);
    let measured = use_signal(|| false);
    let host_mounted = use_signal(|| false);
    let layout_opts = use_hook(|| CopyValue::new((None, None, true, true)));
    let padding = use_signal(|| init_padding);
    let layout = use_signal(|| init_layout);
    let orientation = use_signal(|| BarOrientation::Vertical);
    let reversed = use_signal(|| false);
    let stack_mode = use_signal(|| StackMode::None);
    let band_padding = use_signal(|| (0.20_f64, 0.10_f64));
    let value_domain = use_signal(|| init_domain);
    let value_ticks = use_signal(|| init_ticks);
    let interaction = use_signal(ChartInteractionState::new);
    let tooltip_cursor = use_signal(|| Option::<bool>::None);
    let datum_anchors = use_signal(Vec::new);
    let sync_datum_anchors = use_hook(|| CopyValue::new(Vec::new()));
    let default_index = use_signal(|| Option::<usize>::None);
    let escape_generation = use_signal(|| 0_u64);
    let plot_offset = use_signal(|| (0.0_f64, 0.0_f64));
    let container_handle = use_hook(|| CopyValue::new(None));
    let plot_handle = use_hook(|| CopyValue::new(None));

    use_context_provider(|| ChartContext {
        id: id_sig,
        config: config_sig,
        dataset: dataset_sig,
        canvas_size,
        measured,
        host_mounted,
        layout_opts,
        padding,
        layout,
        orientation,
        reversed,
        stack_mode,
        band_padding,
        value_domain,
        value_ticks,
        interaction,
        tooltip_cursor,
        datum_anchors,
        sync_datum_anchors,
        default_index,
        escape_generation,
        plot_offset,
        container_handle,
        plot_handle,
    })
}

/// Returns the active [`ChartContext`] provided by an ancestor `<Chart>` or
/// [`provide_chart_context`] call.
///
/// # Panics
///
/// Panics if called outside a chart context provider.
#[must_use]
pub fn use_chart() -> ChartContext {
    use_context::<ChartContext>()
}

/// Fallibly returns the active [`ChartContext`] if inside a chart context
/// provider.
#[must_use]
pub fn try_use_chart() -> Option<ChartContext> {
    try_consume_context::<ChartContext>()
}
