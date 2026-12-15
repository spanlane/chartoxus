//! SVG mark primitives (`<Bars>`, `<Spline>`, `<Area>`, `<Points>`, `<Pie>`,
//! `<Arc>`, `<RadarGrid>`, `<RadarSeries>`, `<Labels>`, `<CenterLabel>`).
//!
//! Every mark strictly adheres to the Blitz Native & Web SVG color invariant:
//! series and theme colors are emitted via `style="color: ...;"` paired with
//! `fill="currentColor"`, `stroke="currentColor"`, or `stop-color="currentColor"`.

pub mod area;
pub mod bars;
pub mod labels;
pub mod pie;
pub mod points;
pub mod radar;
pub mod spline;

pub use self::area::{Area, AreaProps};
pub use self::bars::{BarLabelSource, Bars, BarsProps};
pub use self::labels::{CenterLabel, CenterLabelProps, LabelItem, Labels, LabelsProps};
pub use self::pie::{
    Arc, ArcProps, Pie, PieLabelPosition, PieLabelSource, PieProps, PieSecondaryRing,
};
pub use self::points::{Points, PointsProps};
pub use self::radar::{RadarGrid, RadarGridProps, RadarSeries, RadarSeriesProps};
pub use self::spline::{Spline, SplineProps};

use chartcore::{
    BandScale, BarOrientation, LinearScale, PointScale, chart_series_color_var, sanitize_css_value,
};

use crate::context::ChartContext;

/// Default band scale inner padding shared by `<Bars>`, `<Highlight>`, and
/// `band_aligned` marks (`<Spline>`, `<Area>`, `<Points>`).
pub(crate) const DEFAULT_BAND_PADDING_INNER: f64 = 0.2;

/// Default band scale outer padding shared by `<Bars>`, `<Highlight>`, and
/// `band_aligned` marks.
pub(crate) const DEFAULT_BAND_PADDING_OUTER: f64 = 0.1;

/// Default opacity applied to non-active series when another series is focused.
pub(crate) const DEFAULT_DIMMED_OPACITY: f64 = 0.25;

/// Resolves the CSS color string for a series mark, honoring an optional
/// per-datum or caller override (validated via [`sanitize_css_value`]) before
/// falling back to `var(--color-{key}, var(--chart-{slot}))`.
#[must_use]
pub(crate) fn resolve_mark_color(
    series_key: &str,
    series_index: usize,
    override_color: Option<&str>,
) -> String {
    if let Some(raw) = override_color
        && let Some(safe) = sanitize_css_value(raw)
    {
        return safe;
    }
    chart_series_color_var(series_key, series_index)
}

/// Computes the opacity for `series_key` given the currently active series.
#[must_use]
pub(crate) fn resolve_series_opacity(
    active_series: Option<&str>,
    series_key: &str,
    dimmed_opacity: f64,
) -> f64 {
    let dimmed = if dimmed_opacity.is_finite() {
        dimmed_opacity.clamp(0.0, 1.0)
    } else {
        DEFAULT_DIMMED_OPACITY
    };
    match active_series {
        Some(active) if active != series_key => dimmed,
        _ => 1.0,
    }
}

/// Resolves the ordered list of series keys to render, preferring an explicit
/// prop list when provided and non-empty.
#[must_use]
pub(crate) fn resolve_mark_series_keys(
    ctx: &ChartContext,
    override_keys: Option<&[String]>,
) -> Vec<String> {
    match override_keys {
        Some(keys) if !keys.is_empty() => keys.to_vec(),
        _ => ctx.series_keys(),
    }
}

/// Computes the category axis coordinate for `row_index`, using either
/// [`BandScale::center_index`] (when `band_aligned == true`, for Combo charts
/// with `<Bars>`) or [`PointScale::map_index`].
#[must_use]
pub(crate) fn resolve_category_coord(
    row_index: usize,
    band_scale: Option<&BandScale>,
    point_scale: Option<&PointScale>,
) -> Option<f64> {
    if let Some(band) = band_scale {
        band.center_index(row_index)
    } else if let Some(point) = point_scale {
        point.map_index(row_index)
    } else {
        None
    }
}

/// Maps a `(category_coord, value)` pair into screen-space `(x, y)` according
/// to `orientation`.
#[must_use]
pub(crate) fn cartesian_point(
    orientation: BarOrientation,
    category_coord: f64,
    value: f64,
    value_scale: &LinearScale,
) -> Option<(f64, f64)> {
    let v = value_scale.map(value);
    if !category_coord.is_finite() || !v.is_finite() {
        return None;
    }
    match orientation {
        BarOrientation::Vertical => Some((category_coord, v)),
        BarOrientation::Horizontal => Some((v, category_coord)),
    }
}

/// Joins a base `"cx-*"` class with an optional caller-supplied class suffix.
#[must_use]
pub(crate) fn merge_class(base: &str, extra: Option<&str>) -> String {
    match extra {
        Some(suffix) if !suffix.trim().is_empty() => format!("{base} {suffix}"),
        _ => base.to_owned(),
    }
}
