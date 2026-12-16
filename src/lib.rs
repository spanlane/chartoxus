#![forbid(unsafe_code)]

//! Headless, Tailwind-free SVG charting primitives for Dioxus (Web WASM and
//! Blitz Native), powered by `chartcore`.

pub use chartcore;
pub use chartcore::{
    BarCornerMode, RadarRadiusTick, arc_outer_label_point, build_radial_label_arc_path,
    compute_bars_with_corner_mode, compute_exact_nice_ticks, compute_radar_layout_with_radii,
    compute_radar_nice_radius_ticks, compute_radar_radius_ticks, compute_stacked_radial_bars,
    resolve_pie_rings_hit,
};

pub mod charts;
pub mod context;
pub mod primitives;

pub use self::charts::{
    AreaChart, AreaChartProps, BarChart, BarChartProps, LineChart, LineChartProps, PieChart,
    PieChartProps, RadarChart, RadarChartProps, RadialChart, RadialChartProps,
};
pub use self::context::{
    ChartContext, DEFAULT_INITIAL_DIMENSION, next_chart_id, provide_chart_context, try_use_chart,
    use_chart,
};
pub use self::primitives::{
    Arc, ArcProps, Area, AreaProps, Axis, AxisCategoryFormat, AxisCategoryScale, AxisPlacement,
    AxisProps, AxisTickFormat, BarLabelSource, Bars, BarsProps, CHARTOXUS_ANIMATION_CSS,
    CenterLabel, CenterLabelProps, Chart, ChartProps, Grid, GridProps, Highlight, HighlightProps,
    KeyboardHitLayer, KeyboardHitLayerProps, KeyboardHitTarget, LabelItem, Labels, LabelsProps,
    Pie, PieLabelPosition, PieLabelSource, PieProps, PieSecondaryRing, PointerHitSpec,
    PointerOverlay, PointerOverlayProps, Points, PointsProps, RadarGrid, RadarGridProps,
    RadarSeries, RadarSeriesProps, Rule, RuleProps, SeriesLinearGradient,
    SeriesLinearGradientProps, Spline, SplineProps, Svg, SvgProps, TooltipAnchor,
    TooltipAnchorProps, format_axis_tick,
};
