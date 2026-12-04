**taffy > style > grid**

# Module: style::grid

## Contents

**Structs**

- [`GridTemplateArea`](#gridtemplatearea) - Defines a grid area
- [`GridTemplateAreas`](#gridtemplateareas) - Defines the value of the `grid-template-areas` property: the named areas plus the overall
- [`GridTemplateRepetition`](#gridtemplaterepetition) - A typed representation of a `repeat(..)` in `grid-template-*` value
- [`InvalidStringRepetitionValue`](#invalidstringrepetitionvalue) - Error returned when trying to convert a string to a GridTrackRepetition and that string is not
- [`MaxTrackSizingFunction`](#maxtracksizingfunction) - Maximum track sizing function
- [`MinTrackSizingFunction`](#mintracksizingfunction) - Minimum track sizing function
- [`NamedGridLine`](#namedgridline) - Defines a named grid line

**Enums**

- [`ExpandedMaxTrackSizingFunction`](#expandedmaxtracksizingfunction) - The expanded, non-compact representation of a [`MaxTrackSizingFunction`].
- [`ExpandedMinTrackSizingFunction`](#expandedmintracksizingfunction) - The expanded, non-compact representation of a [`MinTrackSizingFunction`].
- [`GenericGridPlacement`](#genericgridplacement) - A grid line placement specification which is generic over the coordinate system that it uses to define
- [`GenericGridTemplateComponent`](#genericgridtemplatecomponent) - A type representing a component in a `grid-template-*` defintion where the type
- [`GridAutoFlow`](#gridautoflow) - Controls whether grid items are placed row-wise or column-wise. And whether the sparse or dense packing algorithm is used.
- [`GridPlacement`](#gridplacement) - A grid line placement specification. Used for grid-[row/column]-[start/end]. Named tracks are not implemented.
- [`GridTemplateComponent`](#gridtemplatecomponent) - An element in a `grid-template-columns` or `grid-template-rows` definition.
- [`RepetitionCount`](#repetitioncount) - The first argument to a repeated track definition. This type represents the type of automatic repetition to perform.

**Traits**

- [`GenericRepetition`](#genericrepetition) - A trait to represent a `repeat()` clause in a `grid-template-*` definition
- [`GridContainerStyle`](#gridcontainerstyle) - The set of styles required for a CSS Grid container
- [`GridItemStyle`](#griditemstyle) - The set of styles required for a CSS Grid item (child of a CSS Grid container)
- [`TemplateLineNames`](#templatelinenames) - A nested list of line names. This is effectively a generic representation of `Vec<Vec<String>>` that allows

**Type Aliases**

- [`TrackSizingFunction`](#tracksizingfunction) - The sizing function for a grid track (row/column)

---

## taffy::style::grid::ExpandedMaxTrackSizingFunction

*Enum*

The expanded, non-compact representation of a [`MaxTrackSizingFunction`].

Obtained via [`MaxTrackSizingFunction::expand`]. Can be converted back into a
[`MaxTrackSizingFunction`] using the [`From`] implementation.

**Variants:**
- `Length(f32)` - An absolute length (see [`MaxTrackSizingFunction::length`])
- `Percent(f32)` - A percentage length (see [`MaxTrackSizingFunction::percent`])
- `Auto` - The automatic keyword (see [`MaxTrackSizingFunction::auto`])
- `MinContent` - The `min-content` keyword (see [`MaxTrackSizingFunction::min_content`])
- `MaxContent` - The `max-content` keyword (see [`MaxTrackSizingFunction::max_content`])
- `FitContentPx(f32)` - A `fit-content(...)` value with a length limit (see [`MaxTrackSizingFunction::fit_content_px`])
- `FitContentPercent(f32)` - A `fit-content(...)` value with a percentage limit (see [`MaxTrackSizingFunction::fit_content_percent`])
- `Fr(f32)` - A fraction of the leftover space (see [`MaxTrackSizingFunction::fr`])

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: MaxTrackSizingFunction) -> Self`



## taffy::style::grid::ExpandedMinTrackSizingFunction

*Enum*

The expanded, non-compact representation of a [`MinTrackSizingFunction`].

Obtained via [`MinTrackSizingFunction::expand`]. Can be converted back into a
[`MinTrackSizingFunction`] using the [`From`] implementation.

**Variants:**
- `Length(f32)` - An absolute length (see [`MinTrackSizingFunction::length`])
- `Percent(f32)` - A percentage length (see [`MinTrackSizingFunction::percent`])
- `Auto` - The automatic keyword (see [`MinTrackSizingFunction::auto`])
- `MinContent` - The `min-content` keyword (see [`MinTrackSizingFunction::min_content`])
- `MaxContent` - The `max-content` keyword (see [`MinTrackSizingFunction::max_content`])

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: MinTrackSizingFunction) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::grid::GenericGridPlacement

*Enum*

A grid line placement specification which is generic over the coordinate system that it uses to define
grid line positions.

`GenericGridPlacement<GridLine>` is aliased as GridPlacement and is exposed to users of Taffy to define styles.
`GenericGridPlacement<OriginZeroLine>` is aliased as OriginZeroGridPlacement and is used internally for placement computations.

**Generic Parameters:**
- LineType

**Variants:**
- `Auto` - Place item according to the auto-placement algorithm, and the parent's grid_auto_flow property
- `Line(LineType)` - Place item at specified line (column or row) index
- `Span(u16)` - Item should span specified number of tracks (columns or rows)

**Methods:**

- `fn into_origin_zero_placement(self: &Self, explicit_track_count: u16) -> GenericGridPlacement<coordinates::OriginZeroLine>` - Apply a mapping function if the [`GridPlacement`] is a `Track`. Otherwise return `self` unmodified.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::grid::GenericGridTemplateComponent

*Enum*

A type representing a component in a `grid-template-*` defintion where the type
representing `repeat()`s is generic

**Generic Parameters:**
- S
- Repetition

**Variants:**
- `Single(TrackSizingFunction)` - A single track sizing function
- `Repeat(Repetition)` - A `repeat()`

**Methods:**

- `fn is_auto_repetition(self: &Self) -> bool` - Whether the track definition is a auto-repeated fragment

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## taffy::style::grid::GenericRepetition

*Trait*

A trait to represent a `repeat()` clause in a `grid-template-*` definition

**Methods:**

- `CustomIdent`: The type that represents `<custom-ident>`s (for named lines)
- `RepetitionTrackList`: The type which represents an iterator over the list of repeated tracks
- `TemplateLineNames`: A nested iterator of line names (nested because each line may have multiple associated names)
- `count`: The repetition count (integer, auto-fill, or auto-fit)
- `tracks`: Get an iterator over the repeated tracks
- `track_count`: Returns the number of repeated tracks
- `lines_names`: Returns an iterator over the lines names



## taffy::style::grid::GridAutoFlow

*Enum*

Controls whether grid items are placed row-wise or column-wise. And whether the sparse or dense packing algorithm is used.

The "dense" packing algorithm attempts to fill in holes earlier in the grid, if smaller items come up later. This may cause items to appear out-of-order, when doing so would fill in holes left by larger items.

Defaults to [`GridAutoFlow::Row`]

[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/grid-auto-flow)

**Variants:**
- `Row` - Items are placed by filling each row in turn, adding new rows as necessary
- `Column` - Items are placed by filling each column in turn, adding new columns as necessary.
- `RowDense` - Combines `Row` with the dense packing algorithm.
- `ColumnDense` - Combines `Column` with the dense packing algorithm.

**Methods:**

- `fn is_dense(self: &Self) -> bool` - Whether grid auto placement uses the sparse placement algorithm or the dense placement algorithm
- `fn primary_axis(self: &Self) -> AbsoluteAxis` - Whether grid auto placement fills areas row-wise or column-wise

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## taffy::style::grid::GridContainerStyle

*Trait*

The set of styles required for a CSS Grid container

**Methods:**

- `Repetition`: The type for a `repeat()` within a grid_template_rows or grid_template_columns
- `TemplateTrackList`: The type returned by grid_template_rows and grid_template_columns
- `AutoTrackList`: The type returned by grid_auto_rows and grid_auto_columns
- `TemplateLineNames`: The type returned by grid_template_row_names and grid_template_column_names
- `GridTemplateAreas`: The type of custom identifiers used to identify named grid lines and areas
- `grid_template_rows`: Defines the track sizing functions (heights) of the grid rows
- `grid_template_columns`: Defines the track sizing functions (widths) of the grid columns
- `grid_auto_rows`: Defines the size of implicitly created rows
- `grid_auto_columns`: Defined the size of implicitly created columns
- `grid_template_areas`: Named grid areas
- `grid_template_area_row_count`: The number of rows in the `grid-template-areas` template (0 if there is no template).
- `grid_template_area_column_count`: The number of columns in the `grid-template-areas` template (0 if there is no template).
- `grid_template_column_names`: Defines the line names for row lines
- `grid_template_row_names`: Defines the size of implicitly created rows
- `grid_auto_flow`: Controls how items get placed into the grid for auto-placed items
- `gap`: How large should the gaps between items in a grid or flex container be?
- `align_content`: How should content contained within this item be aligned in the cross/block axis
- `justify_content`: How should contained within this item be aligned in the main/inline axis
- `align_items`: How this node's children aligned in the cross/block axis?
- `justify_items`: How this node's children should be aligned in the inline axis
- `grid_template_tracks`: Get a grid item's row or column placement depending on the axis passed
- `grid_align_content`: Get a grid container's align-content or justify-content alignment depending on the axis passed



## taffy::style::grid::GridItemStyle

*Trait*

The set of styles required for a CSS Grid item (child of a CSS Grid container)

**Methods:**

- `grid_row`: Defines which row in the grid the item should start and end at
- `grid_column`: Defines which column in the grid the item should start and end at
- `align_self`: How this node should be aligned in the cross/block axis
- `justify_self`: How this node should be aligned in the inline axis
- `grid_placement`: Get a grid item's row or column placement depending on the axis passed



## taffy::style::grid::GridPlacement

*Enum*

A grid line placement specification. Used for grid-[row/column]-[start/end]. Named tracks are not implemented.

Defaults to `GridPlacement::Auto`

[Specification](https://www.w3.org/TR/css3-grid-layout/#typedef-grid-row-start-grid-line)

**Generic Parameters:**
- S

**Variants:**
- `Auto` - Place item according to the auto-placement algorithm, and the parent's grid_auto_flow property
- `Line(coordinates::GridLine)` - Place item at specified line (column or row) index
- `NamedLine(S, i16)` - Place item at specified named line (column or row)
- `Span(u16)` - Item should span specified number of tracks (columns or rows)
- `NamedSpan(S, u16)` - Item should span until the nth line named `<name>`.

**Methods:**

- `fn into_origin_zero_placement_ignoring_named(self: &Self, explicit_track_count: u16) -> GenericGridPlacement<coordinates::OriginZeroLine>` - Apply a mapping function if the [`GridPlacement`] is a `Line`. Otherwise return `self` unmodified.

**Traits:** TaffyAuto

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TaffyGridLine**
  - `fn from_line_index(index: i16) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **TaffyGridSpan**
  - `fn from_span(span: u16) -> Self`



## taffy::style::grid::GridTemplateArea

*Struct*

Defines a grid area

**Generic Parameters:**
- CustomIdent

**Fields:**
- `name: CustomIdent` - The name of the grid area which
- `row_start: u16` - The index of the row at which the grid area starts in grid coordinates.
- `row_end: u16` - The index of the row at which the grid area ends in grid coordinates.
- `column_start: u16` - The index of the column at which the grid area starts in grid coordinates.
- `column_end: u16` - The index of the column at which the grid area end in grid coordinates.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::grid::GridTemplateAreas

*Struct*

Defines the value of the `grid-template-areas` property: the named areas plus the overall
size (in tracks) of the area template.

The template may be larger than the extents of the named areas due to unnamed (`.`) cells,
so the size is stored explicitly.

**Generic Parameters:**
- CustomIdent

**Fields:**
- `areas: std::vec::Vec<GridTemplateArea<CustomIdent>>` - The named grid areas
- `row_count: u16` - The number of rows in the area template
- `column_count: u16` - The number of columns in the area template

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::grid::GridTemplateComponent

*Enum*

An element in a `grid-template-columns` or `grid-template-rows` definition.
Either a track sizing function or a repeat().

See <https://developer.mozilla.org/en-US/docs/Web/CSS/grid-template-columns>

**Generic Parameters:**
- S

**Variants:**
- `Single(TrackSizingFunction)` - A single non-repeated track
- `Repeat(GridTemplateRepetition<S>)` - Automatically generate grid tracks to fit the available space using the specified definite track lengths

**Methods:**

- `fn is_auto_repetition(self: &Self) -> bool` - Whether the track definition is a auto-repeated fragment
- `fn as_component_ref(self: &Self) -> GenericGridTemplateComponent<S, &GridTemplateRepetition<S>>` - Convert a `GridTemplateComponent` into a `GridTemplateComponentRef`

**Traits:** TaffyZero, TaffyAuto, TaffyMaxContent, TaffyMinContent

**Trait Implementations:**

- **From**
  - `fn from(input: MinMax<MinTrackSizingFunction, MaxTrackSizingFunction>) -> Self`
- **FromFr**
  - `fn from_fr<Input>(flex: Input) -> Self`
- **TaffyFitContent**
  - `fn fit_content(argument: LengthPercentage) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromPercent**
  - `fn from_percent<Input>(percent: Input) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`



## taffy::style::grid::GridTemplateRepetition

*Struct*

A typed representation of a `repeat(..)` in `grid-template-*` value

**Generic Parameters:**
- S

**Fields:**
- `count: RepetitionCount` - The number of the times the repeat is repeated
- `tracks: std::vec::Vec<TrackSizingFunction>` - The tracks to repeat
- `line_names: std::vec::Vec<std::vec::Vec<S>>` - The line names for the repeated tracks

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::grid::InvalidStringRepetitionValue

*Struct*

Error returned when trying to convert a string to a GridTrackRepetition and that string is not
either "auto-fit" or "auto-fill"

**Unit Struct**



## taffy::style::grid::MaxTrackSizingFunction

*Struct*

Maximum track sizing function

Specifies the maximum size of a grid track. A grid track will automatically size between it's minimum and maximum size based
on the size of it's contents, the amount of available space, and the sizing constraint the grid is being size under.
See <https://developer.mozilla.org/en-US/docs/Web/CSS/grid-template-columns>

**Tuple Struct**: `()`

**Methods:**

- `fn length(val: f32) -> Self` - An absolute length in some abstract units. Users of Taffy may define what they correspond
- `fn percent(val: f32) -> Self` - A percentage length relative to the size of the containing block.
- `fn auto() -> Self` - The dimension should be automatically computed according to algorithm-specific rules
- `fn min_content() -> Self` - The size should be the "min-content" size.
- `fn max_content() -> Self` - The size should be the "max-content" size.
- `fn fit_content_px(limit: f32) -> Self` - The size should be computed according to the "fit content" formula:
- `fn fit_content_percent(limit: f32) -> Self` - The size should be computed according to the "fit content" formula:
- `fn fr(val: f32) -> Self` - The dimension as a fraction of the total available grid space (`fr` units in CSS)
- `fn from_raw(val: CompactLength) -> Self` - Create a LengthPercentageAuto from a raw `CompactLength`.
- `fn into_raw(self: Self) -> CompactLength` - Get the underlying `CompactLength` representation of the value
- `fn is_intrinsic(self: &Self) -> bool` - Returns true if the max track sizing function is `MinContent`, `MaxContent`, `FitContent` or `Auto`, else false.
- `fn is_max_content_alike(self: &Self) -> bool` - Returns true if the max track sizing function is `MaxContent`, `FitContent` or `Auto` else false.
- `fn is_fr(self: &Self) -> bool` - Returns true if the an Fr value, else false.
- `fn is_auto(self: &Self) -> bool` - Returns true if the is `Auto`, else false.
- `fn is_min_content(self: &Self) -> bool` - Returns true if value is MinContent
- `fn is_max_content(self: &Self) -> bool` - Returns true if value is MaxContent
- `fn is_fit_content(self: &Self) -> bool` - Returns true if value is FitContent(...)
- `fn is_max_or_fit_content(self: &Self) -> bool` - Returns true if value is MaxContent or FitContent(...)
- `fn has_definite_value(self: Self, parent_size: Option<f32>) -> bool` - Returns whether the value can be resolved using `Self::definite_value`
- `fn definite_value<impl Fn(*const (), f32) -> f32>(self: Self, parent_size: Option<f32>, calc_resolver: impl Trait) -> Option<f32>` - Returns fixed point values directly. Attempts to resolve percentage values against
- `fn definite_limit<impl Fn(*const (), f32) -> f32>(self: Self, parent_size: Option<f32>, calc_resolver: impl Trait) -> Option<f32>` - Resolve the maximum size of the track as defined by either:
- `fn resolved_percentage_size<impl Fn(*const (), f32) -> f32>(self: Self, parent_size: f32, calc_resolver: impl Trait) -> Option<f32>` - Resolve percentage values against the passed parent_size, returning Some(value)
- `fn uses_percentage(self: Self) -> bool` - Whether the track sizing functions depends on the size of the parent node
- `fn expand(self: Self) -> ExpandedMaxTrackSizingFunction` - Expand the compact representation into an [`ExpandedMaxTrackSizingFunction`] enum.

**Traits:** TaffyAuto, TaffyZero, TaffyMaxContent, TaffyMinContent, Copy

**Trait Implementations:**

- **FromPercent**
  - `fn from_percent<Input>(value: Input) -> Self`
- **From**
  - `fn from(input: MinTrackSizingFunction) -> Self`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **FromFr**
  - `fn from_fr<Input>(value: Input) -> Self`
- **From**
  - `fn from(input: LengthPercentage) -> Self`
- **From**
  - `fn from(input: LengthPercentageAuto) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(input: Dimension) -> Self`
- **From**
  - `fn from(value: ExpandedMaxTrackSizingFunction) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TaffyFitContent**
  - `fn fit_content(argument: LengthPercentage) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::grid::MinTrackSizingFunction

*Struct*

Minimum track sizing function

Specifies the minimum size of a grid track. A grid track will automatically size between it's minimum and maximum size based
on the size of it's contents, the amount of available space, and the sizing constraint the grid is being size under.
See <https://developer.mozilla.org/en-US/docs/Web/CSS/grid-template-columns>

**Tuple Struct**: `()`

**Methods:**

- `fn length(val: f32) -> Self` - An absolute length in some abstract units. Users of Taffy may define what they correspond
- `fn percent(val: f32) -> Self` - A percentage length relative to the size of the containing block.
- `fn auto() -> Self` - The dimension should be automatically computed according to algorithm-specific rules
- `fn min_content() -> Self` - The size should be the "min-content" size.
- `fn max_content() -> Self` - The size should be the "max-content" size.
- `fn from_raw(val: CompactLength) -> Self` - Create a LengthPercentageAuto from a raw `CompactLength`.
- `fn into_raw(self: Self) -> CompactLength` - Get the underlying `CompactLength` representation of the value
- `fn is_intrinsic(self: &Self) -> bool` - Returns true if the min track sizing function is `MinContent`, `MaxContent` or `Auto`, else false.
- `fn is_min_or_max_content(self: &Self) -> bool` - Returns true if the min track sizing function is `MinContent` or `MaxContent`, else false.
- `fn is_fr(self: &Self) -> bool` - Returns true if the value is an fr value
- `fn is_auto(self: &Self) -> bool` - Returns true if the is `Auto`, else false.
- `fn is_min_content(self: &Self) -> bool` - Returns true if value is MinContent
- `fn is_max_content(self: &Self) -> bool` - Returns true if value is MaxContent
- `fn definite_value<impl Fn(*const (), f32) -> f32>(self: Self, parent_size: Option<f32>, calc_resolver: impl Trait) -> Option<f32>` - Returns fixed point values directly. Attempts to resolve percentage values against
- `fn resolved_percentage_size<impl Fn(*const (), f32) -> f32>(self: Self, parent_size: f32, calc_resolver: impl Trait) -> Option<f32>` - Resolve percentage values against the passed parent_size, returning Some(value)
- `fn uses_percentage(self: Self) -> bool` - Whether the track sizing functions depends on the size of the parent node
- `fn expand(self: Self) -> ExpandedMinTrackSizingFunction` - Expand the compact representation into an [`ExpandedMinTrackSizingFunction`] enum.

**Traits:** TaffyMinContent, Copy, TaffyAuto, TaffyZero, TaffyMaxContent

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(input: LengthPercentage) -> Self`
- **From**
  - `fn from(input: LengthPercentageAuto) -> Self`
- **FromPercent**
  - `fn from_percent<Input>(value: Input) -> Self`
- **From**
  - `fn from(input: Dimension) -> Self`
- **From**
  - `fn from(input: MaxTrackSizingFunction) -> Self`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **From**
  - `fn from(value: ExpandedMinTrackSizingFunction) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::grid::NamedGridLine

*Struct*

Defines a named grid line

**Generic Parameters:**
- CustomIdent

**Fields:**
- `name: CustomIdent` - The name of the grid area which
- `index: u16` - The index of the row at which the grid area starts in grid coordinates.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::grid::RepetitionCount

*Enum*

The first argument to a repeated track definition. This type represents the type of automatic repetition to perform.

See <https://www.w3.org/TR/css-grid-1/#auto-repeat> for an explanation of how auto-repeated track definitions work
and the difference between AutoFit and AutoFill.

**Variants:**
- `AutoFill` - Auto-repeating tracks should be generated to fit the container
- `AutoFit` - Auto-repeating tracks should be generated to fit the container
- `Count(u16)` - The specified tracks should be repeated exacts N times

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: u16) -> Self`
- **TryFrom**
  - `fn try_from(value: &str) -> Result<Self, InvalidStringRepetitionValue>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## taffy::style::grid::TemplateLineNames

*Trait*

A nested list of line names. This is effectively a generic representation of `Vec<Vec<String>>` that allows
both the collection and string type to be customised.

**Methods:**

- `LineNameSet`: A simple list line names. This is effectively a generic representation of `VecString>` that allows



## taffy::style::grid::TrackSizingFunction

*Type Alias*: `crate::geometry::MinMax<MinTrackSizingFunction, MaxTrackSizingFunction>`

The sizing function for a grid track (row/column)

May either be a MinMax variant which specifies separate values for the min-/max- track sizing functions
or a scalar value which applies to both track sizing functions.



