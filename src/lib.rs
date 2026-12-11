#![forbid(unsafe_code)]

//! Headless, Tailwind-free SVG charting primitives for Dioxus (Web WASM and
//! Blitz Native), powered by `chartcore`.

pub use chartcore;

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
    Arc, ArcProps, Area, AreaProps, Axis, AxisPlacement, AxisProps, AxisTickFormat, Bars,
    BarsProps, CenterLabel, CenterLabelProps, Chart, ChartProps, Grid, GridProps, Highlight,
    HighlightProps, KeyboardHitLayer, KeyboardHitLayerProps, KeyboardHitTarget, LabelItem, Labels,
    LabelsProps, Pie, PieProps, PointerHitSpec, PointerOverlay, PointerOverlayProps, Points,
    PointsProps, RadarGrid, RadarGridProps, RadarSeries, RadarSeriesProps, Rule, RuleProps,
    SeriesLinearGradient, SeriesLinearGradientProps, Spline, SplineProps, Svg, SvgProps,
    TooltipAnchor, TooltipAnchorProps, format_axis_tick,
};
