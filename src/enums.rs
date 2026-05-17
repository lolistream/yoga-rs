//! All Yoga enums, mirroring `yoga/YGEnums.h` and `yoga/enums/*.h` from upstream.
//!
//! Variant discriminants match the upstream C ABI exactly.

#![allow(non_upper_case_globals)]

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Align {
    Auto = 0,
    FlexStart = 1,
    Center = 2,
    FlexEnd = 3,
    Stretch = 4,
    Baseline = 5,
    SpaceBetween = 6,
    SpaceAround = 7,
    SpaceEvenly = 8,
    Start = 9,
    End = 10,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum BoxSizing {
    BorderBox = 0,
    ContentBox = 1,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Dimension {
    Width = 0,
    Height = 1,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Direction {
    Inherit = 0,
    LTR = 1,
    RTL = 2,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Display {
    Flex = 0,
    None = 1,
    Contents = 2,
    Grid = 3,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Edge {
    Left = 0,
    Top = 1,
    Right = 2,
    Bottom = 3,
    Start = 4,
    End = 5,
    Horizontal = 6,
    Vertical = 7,
    All = 8,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Errata(pub i32);

impl Errata {
    pub const NONE: Errata = Errata(0);
    pub const STRETCH_FLEX_BASIS: Errata = Errata(1);
    pub const ABSOLUTE_POSITION_WITHOUT_INSETS_EXCLUDES_PADDING: Errata = Errata(2);
    pub const ABSOLUTE_PERCENT_AGAINST_INNER_SIZE: Errata = Errata(4);
    pub const ALL: Errata = Errata(2147483647);
    pub const CLASSIC: Errata = Errata(2147483646);

    pub fn contains(self, other: Errata) -> bool {
        (self.0 & other.0) == other.0 && other.0 != 0
    }
}

impl std::ops::BitOr for Errata {
    type Output = Errata;
    fn bitor(self, rhs: Errata) -> Errata {
        Errata(self.0 | rhs.0)
    }
}

impl std::ops::BitAnd for Errata {
    type Output = Errata;
    fn bitand(self, rhs: Errata) -> Errata {
        Errata(self.0 & rhs.0)
    }
}

impl std::ops::Not for Errata {
    type Output = Errata;
    fn not(self) -> Errata {
        Errata(!self.0)
    }
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum ExperimentalFeature {
    WebFlexBasis = 0,
    FixFlexBasisFitContent = 1,
}

pub const EXPERIMENTAL_FEATURE_COUNT: usize = 2;

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum FlexDirection {
    Column = 0,
    ColumnReverse = 1,
    Row = 2,
    RowReverse = 3,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridTrackType {
    Auto = 0,
    Points = 1,
    Percent = 2,
    Fr = 3,
    Minmax = 4,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Gutter {
    Column = 0,
    Row = 1,
    All = 2,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Justify {
    Auto = 0,
    FlexStart = 1,
    Center = 2,
    FlexEnd = 3,
    SpaceBetween = 4,
    SpaceAround = 5,
    SpaceEvenly = 6,
    Stretch = 7,
    Start = 8,
    End = 9,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Error = 0,
    Warn = 1,
    Info = 2,
    Debug = 3,
    Verbose = 4,
    Fatal = 5,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum MeasureMode {
    Undefined = 0,
    Exactly = 1,
    AtMost = 2,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum NodeType {
    Default = 0,
    Text = 1,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Overflow {
    Visible = 0,
    Hidden = 1,
    Scroll = 2,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum PositionType {
    Static = 0,
    Relative = 1,
    Absolute = 2,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Unit {
    Undefined = 0,
    Point = 1,
    Percent = 2,
    Auto = 3,
    MaxContent = 4,
    FitContent = 5,
    Stretch = 6,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Wrap {
    NoWrap = 0,
    Wrap = 1,
    WrapReverse = 2,
}

/// Physical edges (subset of `Edge`), used internally.
#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum PhysicalEdge {
    Left = 0,
    Top = 1,
    Right = 2,
    Bottom = 3,
}

impl Edge {
    pub fn as_usize(self) -> usize {
        self as usize
    }
}

impl Dimension {
    pub fn as_usize(self) -> usize {
        self as usize
    }
}

impl Gutter {
    pub fn as_usize(self) -> usize {
        self as usize
    }
}

impl PhysicalEdge {
    pub fn as_usize(self) -> usize {
        self as usize
    }
}

// ---- FlexDirection helpers (yoga/algorithm/FlexDirection.h) ----

impl FlexDirection {
    pub fn is_row(self) -> bool {
        matches!(self, FlexDirection::Row | FlexDirection::RowReverse)
    }
    pub fn is_column(self) -> bool {
        matches!(self, FlexDirection::Column | FlexDirection::ColumnReverse)
    }
    pub fn is_row_reverse(self) -> bool {
        matches!(self, FlexDirection::RowReverse)
    }
    pub fn is_column_reverse(self) -> bool {
        matches!(self, FlexDirection::ColumnReverse)
    }

    pub fn resolve(self, direction: Direction) -> FlexDirection {
        if direction == Direction::RTL {
            match self {
                FlexDirection::Row => FlexDirection::RowReverse,
                FlexDirection::RowReverse => FlexDirection::Row,
                _ => self,
            }
        } else {
            self
        }
    }

    pub fn resolve_cross(self, direction: Direction) -> FlexDirection {
        if self.is_column() {
            FlexDirection::Row.resolve(direction)
        } else {
            FlexDirection::Column
        }
    }

    pub fn flex_start_edge(self) -> PhysicalEdge {
        match self {
            FlexDirection::Column => PhysicalEdge::Top,
            FlexDirection::ColumnReverse => PhysicalEdge::Bottom,
            FlexDirection::Row => PhysicalEdge::Left,
            FlexDirection::RowReverse => PhysicalEdge::Right,
        }
    }

    pub fn flex_end_edge(self) -> PhysicalEdge {
        match self {
            FlexDirection::Column => PhysicalEdge::Bottom,
            FlexDirection::ColumnReverse => PhysicalEdge::Top,
            FlexDirection::Row => PhysicalEdge::Right,
            FlexDirection::RowReverse => PhysicalEdge::Left,
        }
    }

    pub fn inline_start_edge(self, direction: Direction) -> PhysicalEdge {
        if self.is_row() {
            if direction == Direction::RTL {
                PhysicalEdge::Right
            } else {
                PhysicalEdge::Left
            }
        } else {
            PhysicalEdge::Top
        }
    }

    pub fn inline_end_edge(self, direction: Direction) -> PhysicalEdge {
        if self.is_row() {
            if direction == Direction::RTL {
                PhysicalEdge::Left
            } else {
                PhysicalEdge::Right
            }
        } else {
            PhysicalEdge::Bottom
        }
    }

    pub fn dimension(self) -> Dimension {
        if self.is_row() {
            Dimension::Width
        } else {
            Dimension::Height
        }
    }
}

impl Dimension {
    pub fn flex_direction(self) -> FlexDirection {
        match self {
            Dimension::Width => FlexDirection::Row,
            Dimension::Height => FlexDirection::Column,
        }
    }
}
