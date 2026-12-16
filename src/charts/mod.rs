//! High-level ergonomic charts (`BarChart`, `LineChart`, `AreaChart`,
//! `PieChart`, `RadarChart`, `RadialChart`) composed strictly from
//! [`crate::primitives`].

pub mod area;
pub mod bar;
pub mod line;
pub mod pie;
pub mod radar;
pub mod radial;

pub use self::area::{AreaChart, AreaChartProps};
pub use self::bar::{BarChart, BarChartProps};
pub use self::line::{LineChart, LineChartProps};
pub use self::pie::{PieChart, PieChartProps};
pub use self::radar::{RadarChart, RadarChartProps};
pub use self::radial::{RadialChart, RadialChartProps};

use chartcore::{
    BarOrientation, ChartConfig, ChartDataset, ChartDatum, CurveKind, StackMode,
    chart_series_color_var, compute_stack, format_chart_number, sanitize_css_value,
};
use dioxus::prelude::{Attribute, ReadableExt};

use crate::context::ChartContext;
use crate::primitives::overlay::{KeyboardHitTarget, PointerHitSpec};

/// Converts an optional `Vec<ChartDatum>` prop into `Option<ChartDataset>`,
/// returning `None` when empty so `<Chart>` can fall back to an outer
/// [`ChartContext`] dataset.
#[must_use]
pub(crate) fn dataset_from_prop(data: &[ChartDatum]) -> Option<ChartDataset> {
    if data.is_empty() {
        None
    } else {
        Some(ChartDataset::from_datums(data.to_vec()))
    }
}

/// Converts a `series: Vec<String>` prop into an optional override slice.
#[must_use]
pub(crate) fn series_override(series: &[String]) -> Option<Vec<String>> {
    if series.is_empty() {
        None
    } else {
        Some(series.to_vec())
    }
}

/// Resolves the effective [`StackMode`] from `stacked` and an optional
/// explicit `stack_mode` override.
#[must_use]
pub(crate) fn resolve_stack_mode(stacked: bool, stack_mode: Option<StackMode>) -> StackMode {
    stack_mode.unwrap_or(if stacked {
        StackMode::Stacked
    } else {
        StackMode::None
    })
}

/// Resolves the effective [`CurveKind`] from `smooth` and an optional explicit
/// `curve` override.
#[must_use]
pub(crate) fn resolve_curve(smooth: bool, curve: Option<CurveKind>) -> CurveKind {
    curve.unwrap_or(if smooth {
        CurveKind::MonotoneX
    } else {
        CurveKind::Linear
    })
}

/// Returns `Some("3 3")` when `grid_dashed` is `true`.
#[must_use]
pub(crate) fn grid_dasharray(grid_dashed: bool) -> Option<String> {
    grid_dashed.then(|| "3 3".to_owned())
}

/// Joins a base `"cx-*"` chart class with an optional caller-supplied class.
#[must_use]
pub(crate) fn chart_class(base: &str, extra: Option<&str>) -> Option<String> {
    Some(match extra {
        Some(suffix) if !suffix.trim().is_empty() => format!("{base} {suffix}"),
        _ => base.to_owned(),
    })
}

/// Ensures a default `data-slot` attribute is present on forwarded chart attributes.
#[must_use]
pub(crate) fn with_default_slot(mut attrs: Vec<Attribute>, slot: &'static str) -> Vec<Attribute> {
    if !attrs.iter().any(|a| a.name == "data-slot") {
        attrs.push(Attribute::new("data-slot", slot, None, false));
    }
    attrs
}

/// Resolves a polar slice/ring CSS color, preferring explicit datum color,
/// matching row key, matching config key (exact or lowercased), positional
/// config key, and finally `var(--color-{key}, var(--chart-{slot}))`.
#[must_use]
pub(crate) fn resolve_polar_datum_color(
    config: &ChartConfig,
    label: &str,
    row_key: Option<&str>,
    row_index: usize,
    datum_color: Option<&str>,
) -> String {
    if let Some(raw) = datum_color
        && let Some(safe) = sanitize_css_value(raw)
    {
        return safe;
    }
    if let Some(rk) = row_key
        && config.get(rk).is_some()
    {
        return chart_series_color_var(rk, row_index);
    }
    if config.get(label).is_some() {
        return chart_series_color_var(label, row_index);
    }
    let lower = label.to_ascii_lowercase();
    if config.get(&lower).is_some() {
        return chart_series_color_var(&lower, row_index);
    }
    let keys = config.series_keys();
    if keys.len() > 1
        && let Some(key) = keys.get(row_index)
    {
        return chart_series_color_var(key, row_index);
    }
    chart_series_color_var(row_key.unwrap_or(&lower), row_index)
}

/// Builds a compact accessible label for a cartesian datum row.
#[must_use]
fn cartesian_row_aria_label(
    row: &chartcore::ChartDatum,
    series_keys: &[String],
    config: &ChartConfig,
) -> String {
    let mut parts = Vec::new();
    for key in series_keys {
        if let Some(val) = row.try_value_for(key) {
            let name = config.get(key).map(|c| c.label.as_str()).unwrap_or(key);
            parts.push(format!("{name}: {}", format_chart_number(val)));
        }
    }
    if parts.is_empty() {
        row.label.clone()
    } else {
        format!("{}: {}", row.label, parts.join(", "))
    }
}

/// Computes `(PointerHitSpec, Vec<KeyboardHitTarget>)` for cartesian charts
/// (`BarChart`, `LineChart`, `AreaChart`) directly from live [`ChartContext`].
#[must_use]
pub(crate) fn build_cartesian_interaction(
    ctx: &ChartContext,
    series_keys: &[String],
    band_aligned: bool,
    band_padding_inner: f64,
    band_padding_outer: f64,
) -> (PointerHitSpec, Vec<KeyboardHitTarget>) {
    let dataset = ctx.dataset.read();
    let config = ctx.config.read();
    let layout = *ctx.layout.read();
    let orientation = *ctx.orientation.read();
    let stack_mode = *ctx.stack_mode.read();
    let value_scale = ctx.linear_value_scale();

    let n = dataset.len();
    let mut centers = Vec::with_capacity(n);
    let mut anchors = Vec::with_capacity(n);
    let mut targets = Vec::with_capacity(n);

    let band_scale =
        band_aligned.then(|| ctx.category_band_scale(band_padding_inner, band_padding_outer));
    let point_scale = (!band_aligned).then(|| ctx.category_point_scale(0.0));
    let stacked = matches!(
        stack_mode,
        StackMode::Stacked | StackMode::Expand | StackMode::Diverging
    )
    .then(|| compute_stack(&dataset, series_keys, stack_mode));

    let slot_span = match orientation {
        BarOrientation::Vertical => {
            if let Some(ref b) = band_scale {
                b.bandwidth().max(8.0)
            } else if n > 1 {
                (layout.plot_width / (n - 1) as f64).max(8.0)
            } else {
                layout.plot_width.max(8.0)
            }
        }
        BarOrientation::Horizontal => {
            if let Some(ref b) = band_scale {
                b.bandwidth().max(8.0)
            } else if n > 1 {
                (layout.plot_height / (n - 1) as f64).max(8.0)
            } else {
                layout.plot_height.max(8.0)
            }
        }
    };

    for (row_idx, row) in dataset.rows.iter().enumerate() {
        let cat_center = if let Some(ref b) = band_scale {
            b.center_index(row_idx)
        } else if let Some(ref p) = point_scale {
            p.map_index(row_idx)
        } else {
            None
        };

        let Some(center) = cat_center.filter(|v| v.is_finite()) else {
            continue;
        };

        // Pick representative anchor value:
        // - For band-aligned bar charts (`band_aligned == true`), use the mean
        //   of bar segment value midpoints (matching Recharts
        //   `selectTooltipCoordinate` below/above flip on all bar/tooltip
        //   charts; live pointer hover still tracks pointer coordinates).
        // - For point-aligned charts (area/line), use stacked outer extent when
        //   stacked, otherwise the largest-magnitude finite value across active
        //   series.
        let rep_val: Option<f64> = if band_aligned {
            let mut sum = 0.0_f64;
            let mut count = 0_usize;
            if let Some(ref stack) = stacked {
                for k in series_keys {
                    if let Some((y0, y1)) = stack.interval(k, row_idx)
                        && y0.is_finite()
                        && y1.is_finite()
                    {
                        sum += (y0 + y1) * 0.5;
                        count += 1;
                    }
                }
            } else {
                for k in series_keys {
                    if let Some(v) = row.try_value_for(k)
                        && v.is_finite()
                    {
                        sum += v * 0.5;
                        count += 1;
                    }
                }
            }
            (count > 0).then(|| sum / count as f64)
        } else if let Some(ref stack) = stacked {
            series_keys
                .iter()
                .filter_map(|k| stack.interval(k, row_idx))
                .map(|(y0, y1)| if y1.abs() >= y0.abs() { y1 } else { y0 })
                .max_by(|a, b| a.total_cmp(b))
        } else {
            series_keys
                .iter()
                .filter_map(|k| row.try_value_for(k))
                .max_by(|a, b| a.total_cmp(b))
        };

        let (ax, ay, tx, ty, tw, th) = match orientation {
            BarOrientation::Vertical => {
                let vy = rep_val
                    .map(|v| value_scale.map(v))
                    .filter(|v| v.is_finite())
                    .unwrap_or(layout.plot_y + layout.plot_height * 0.5);
                let left = (center - slot_span * 0.5).max(layout.plot_x);
                let width = slot_span.min(layout.plot_x + layout.plot_width - left).max(1.0);
                (center, vy, left, layout.plot_y, width, layout.plot_height.max(1.0))
            }
            BarOrientation::Horizontal => {
                let vx = rep_val
                    .map(|v| value_scale.map(v))
                    .filter(|v| v.is_finite())
                    .unwrap_or(layout.plot_x + layout.plot_width * 0.5);
                let top = (center - slot_span * 0.5).max(layout.plot_y);
                let height = slot_span.min(layout.plot_y + layout.plot_height - top).max(1.0);
                (vx, center, layout.plot_x, top, layout.plot_width.max(1.0), height)
            }
        };

        centers.push(center);
        anchors.push((ax, ay));
        targets.push(KeyboardHitTarget {
            datum_index: row_idx,
            series_key: None,
            label: cartesian_row_aria_label(row, series_keys, &config),
            x: tx,
            y: ty,
            width: tw,
            height: th,
            anchor_x: ax,
            anchor_y: ay,
        });
    }

    let spec = match orientation {
        BarOrientation::Vertical => PointerHitSpec::CartesianBand { centers, anchors },
        BarOrientation::Horizontal => PointerHitSpec::HorizontalBand { centers, anchors },
    };

    (spec, targets)
}
