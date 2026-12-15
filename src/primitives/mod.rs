//! Compositional chart primitives (`<Chart>`, `<Svg>`, `<Grid>`, `<Axis>`,
//! `<Rule>`, `<Highlight>`, `<PointerOverlay>`, `<KeyboardHitLayer>`,
//! `<TooltipAnchor>`, and SVG marks in [`marks`]).

pub mod axis;
pub mod chart;
pub mod grid;
pub mod marks;
pub mod overlay;
pub mod rule;
pub mod svg;

pub use self::axis::{
    Axis, AxisCategoryFormat, AxisCategoryScale, AxisPlacement, AxisProps, AxisTickFormat,
    format_axis_tick,
};
pub use self::chart::{Chart, ChartProps};
pub use self::grid::{Grid, GridProps};
pub use self::marks::{
    Arc, ArcProps, Area, AreaProps, BarLabelSource, Bars, BarsProps, CenterLabel, CenterLabelProps,
    LabelItem, Labels, LabelsProps, Pie, PieLabelPosition, PieLabelSource, PieProps,
    PieSecondaryRing, Points, PointsProps, RadarGrid, RadarGridProps, RadarSeries,
    RadarSeriesProps, Spline, SplineProps,
};
pub use self::overlay::{
    Highlight, HighlightProps, KeyboardHitLayer, KeyboardHitLayerProps, KeyboardHitTarget,
    PointerHitSpec, PointerOverlay, PointerOverlayProps, TooltipAnchor, TooltipAnchorProps,
};
pub use self::rule::{Rule, RuleProps};
pub use self::svg::{
    CHARTOXUS_ANIMATION_CSS, SeriesLinearGradient, SeriesLinearGradientProps, Svg, SvgProps,
};
