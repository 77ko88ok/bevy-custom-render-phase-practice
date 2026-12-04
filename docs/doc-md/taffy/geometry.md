**taffy > geometry**

# Module: geometry

## Contents

**Structs**

- [`Line`](#line) - An abstract "line". Represents any type that has a start and an end
- [`MinMax`](#minmax) - Generic struct which holds a "min" value and a "max" value
- [`Point`](#point) - A 2-dimensional coordinate.
- [`Rect`](#rect) - An axis-aligned UI rectangle
- [`Size`](#size) - The width and height of a [`Rect`]

**Enums**

- [`AbsoluteAxis`](#absoluteaxis) - The simple absolute horizontal and vertical axis
- [`AbstractAxis`](#abstractaxis) - The CSS abstract axis

---

## taffy::geometry::AbsoluteAxis

*Enum*

The simple absolute horizontal and vertical axis

**Variants:**
- `Horizontal` - The horizontal axis
- `Vertical` - The vertical axis

**Methods:**

- `fn other_axis(self: &Self) -> Self` - Returns the other variant of the enum

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(value: RequestedAxis) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::geometry::AbstractAxis

*Enum*

The CSS abstract axis
<https://www.w3.org/TR/css-writing-modes-3/#abstract-axes>

**Variants:**
- `Inline` - The axis in the inline dimension, i.e. the horizontal axis in horizontal writing modes and the vertical axis in vertical writing modes.
- `Block` - The axis in the block dimension, i.e. the vertical axis in horizontal writing modes and the horizontal axis in vertical writing modes.

**Methods:**

- `fn other(self: &Self) -> AbstractAxis` - Returns the other variant of the enum
- `fn as_abs_naive(self: &Self) -> AbsoluteAxis` - Convert an `AbstractAxis` into an `AbsoluteAxis` naively assuming that the Inline axis is Horizontal

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::geometry::Line

*Struct*

An abstract "line". Represents any type that has a start and an end

**Generic Parameters:**
- T

**Fields:**
- `start: T` - The start position of a line
- `end: T` - The end position of a line

**Methods:**

- `fn is_definite(self: &Self) -> bool` - Whether the track position is definite in this axis (or the item will need auto placement)
- `fn resolve_definite_grid_lines(self: &Self) -> Line<OriginZeroLine>` - If at least one of the of the start and end positions is a track index then the other end can be resolved
- `fn resolve_absolutely_positioned_grid_tracks(self: &Self) -> Line<Option<OriginZeroLine>>` - For absolutely positioned items:
- `fn resolve_indefinite_grid_tracks(self: &Self, start: OriginZeroLine) -> Line<OriginZeroLine>` - If neither of the start and end positions is a track index then the other end can be resolved
- `fn is_definite(self: &Self) -> bool` - Whether the track position is definite in this axis (or the item will need auto placement)
- `fn is_definite(self: &Self) -> bool` - Whether the track position is definite in this axis (or the item will need auto placement)
- `fn into_origin_zero(self: &Self, explicit_track_count: u16) -> Line<GenericGridPlacement<coordinates::OriginZeroLine>>` - Apply a mapping function if the [`GridPlacement`] is a `Track`. Otherwise return `self` unmodified.
- `fn percent<Input>(percent_value: Input) -> Self` - Returns a Line where both the start and end values are the constant percent value of the contained type
- `fn into_origin_zero_ignoring_named(self: &Self, explicit_track_count: u16) -> Line<GenericGridPlacement<coordinates::OriginZeroLine>>` - Apply a mapping function if the [`GridPlacement`] is a `Line`. Otherwise return `self` unmodified.
- `fn min_content() -> Self` - Returns a Line where both the start and end values are the min_content value of the contained type
- `fn indefinite_span(self: &Self) -> u16` - Resolves the span for an indefinite placement (a placement that does not consist of two `Track`s).
- `fn length<Input>(value: Input) -> Self` - Returns a Line where both the start and end values are the same given absolute length
- `fn auto() -> Self` - Returns a Line where both the start and end values are the auto value of the contained type
- `fn fit_content(argument: LengthPercentage) -> Self` - Returns a Line with start and end set to the same `fit-content(…)` value
- `fn sum(self: &Self) -> <T as Add>::Output` - Adds the start and end values together and returns the result
- `fn zero() -> Self` - Returns a Line where both the start and end values are the zero value of the contained type
- `fn map<R, F>(self: Self, f: F) -> Line<R>` - Applies the function `f` to both the width and height
- `fn max_content() -> Self` - Returns a Line where both the start and end values are the max_content value of the contained type

**Traits:** TaffyMaxContent, Eq, TaffyMinContent, TaffyAuto, TaffyZero, Copy

**Trait Implementations:**

- **TaffyGridSpan**
  - `fn from_span(span: u16) -> Self`
- **Default**
  - `fn default() -> Self`
- **FromPercent**
  - `fn from_percent<Input>(percent: Input) -> Self`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TaffyFitContent**
  - `fn fit_content(argument: LengthPercentage) -> Self`
- **TaffyGridLine**
  - `fn from_line_index(index: i16) -> Self`



## taffy::geometry::MinMax

*Struct*

Generic struct which holds a "min" value and a "max" value

**Generic Parameters:**
- Min
- Max

**Fields:**
- `min: Min` - The value representing the minimum
- `max: Max` - The value representing the maximum

**Methods:**

- `fn min_sizing_function(self: &Self) -> MinTrackSizingFunction` - Extract the min track sizing function
- `fn max_sizing_function(self: &Self) -> MaxTrackSizingFunction` - Extract the max track sizing function
- `fn has_fixed_component(self: &Self) -> bool` - Determine whether at least one of the components ("min" and "max") are fixed sizing function

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::geometry::Point

*Struct*

A 2-dimensional coordinate.

When used in association with a [`Rect`], represents the top-left corner.

**Generic Parameters:**
- T

**Fields:**
- `x: T` - The x-coordinate
- `y: T` - The y-coordinate

**Methods:**

- `fn length<Input>(value: Input) -> Self` - Returns a Point where x and y values are the same given absolute length
- `fn auto() -> Self` - Returns a Point where both the x and y values are the auto value of the contained type
- `fn fit_content(argument: LengthPercentage) -> Self` - Returns a Point with x and y set to the same `fit-content(…)` value
- `fn zero() -> Self` - Returns a Point where both the x and y values are the zero value of the contained type
- `fn max_content() -> Self` - Returns a Point where both the x and y values are the max_content value of the contained type
- `fn map<R, F>(self: Self, f: F) -> Point<R>` - Applies the function `f` to both the x and y
- `fn get(self: Self, axis: AbstractAxis) -> T` - Gets the extent of the specified layout axis
- `fn transpose(self: Self) -> Point<T>` - Swap x and y components
- `fn set(self: & mut Self, axis: AbstractAxis, value: T)` - Sets the extent of the specified layout axis
- `fn percent<Input>(percent_value: Input) -> Self` - Returns a Point where both the x and y values are the constant percent value of the contained type
- `fn min_content() -> Self` - Returns a Point where both the x and y values are the min_content value of the contained type

**Traits:** TaffyAuto, TaffyZero, Copy, TaffyMaxContent, Eq, TaffyMinContent

**Trait Implementations:**

- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TaffyFitContent**
  - `fn fit_content(argument: LengthPercentage) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, rhs: Point<U>) -> <Self as >::Output`
- **FromPercent**
  - `fn from_percent<Input>(percent: Input) -> Self`



## taffy::geometry::Rect

*Struct*

An axis-aligned UI rectangle

**Generic Parameters:**
- T

**Fields:**
- `left: T` - This can represent either the x-coordinate of the starting edge,
- `right: T` - This can represent either the x-coordinate of the ending edge,
- `top: T` - This can represent either the y-coordinate of the top edge,
- `bottom: T` - This can represent either the y-coordinate of the bottom edge,

**Methods:**

- `fn new(start: f32, end: f32, top: f32, bottom: f32) -> Self` - Creates a new Rect
- `fn union(self: Self, other: Self) -> Self` - Returns the smallest rectangle that contains both `self` and `other`, where the fields
- `fn fit_content(argument: LengthPercentage) -> Self` - Returns a Rect where the left, right, top and bottom values are all constant fit_content value of the contained type
- `fn map<R, F>(self: Self, f: F) -> Rect<R>` - Applies the function `f` to the left, right, top, and bottom properties
- `fn horizontal_components(self: Self) -> Line<T>` - Returns a `Line<T>` representing the left and right properties of the Rect
- `fn vertical_components(self: Self) -> Line<T>` - Returns a `Line<T>` containing the top and bottom properties of the Rect
- `fn from_length(start: f32, end: f32, top: f32, bottom: f32) -> Self` - Create a new Rect with length values
- `fn from_percent(start: f32, end: f32, top: f32, bottom: f32) -> Self` - Create a new Rect with percentage values
- `fn length<Input>(value: Input) -> Self` - Returns a Rect where the left, right, top and bottom values are all the same given absolute length
- `fn grid_axis_sum(self: Self, axis: AbsoluteAxis) -> <T as Add>::Output` - Get either the width or height depending on the AbsoluteAxis passed in
- `fn zero() -> Self` - Returns a Rect where the left, right, top, and bottom values are all the zero value of the contained type
- `fn percent<Input>(percent_value: Input) -> Self` - Returns a Rect where the left, right, top and bottom values are all constant percent value of the contained type
- `fn auto() -> Self` - Returns a Rect where the left, right, top, and bottom values are all the auto value of the contained type
- `fn min_content() -> Self` - Returns a Rect where the left, right, top, and bottom values are all the min_content value of the contained type
- `fn horizontal_axis_sum(self: &Self) -> U` - The sum of [`Rect.start`](Rect) and [`Rect.end`](Rect)
- `fn vertical_axis_sum(self: &Self) -> U` - The sum of [`Rect.top`](Rect) and [`Rect.bottom`](Rect)
- `fn sum_axes(self: &Self) -> Size<U>` - Both horizontal_axis_sum and vertical_axis_sum as a `Size<T>`
- `fn max_content() -> Self` - Returns a Rect where the left, right, top, and bottom values are all the max_content value of the contained type

**Traits:** TaffyAuto, TaffyZero, Copy, TaffyMaxContent, Eq, TaffyMinContent

**Trait Implementations:**

- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TaffyFitContent**
  - `fn fit_content(argument: LengthPercentage) -> Self`
- **ResolveOrZero**
  - `fn resolve_or_zero<impl Fn(*const (), f32) -> f32>(self: Self, context: f32, calc: impl Trait) -> Rect<Out>` - Converts any `parent`-relative values for Rect into an absolute Rect
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **ResolveOrZero**
  - `fn resolve_or_zero<impl Fn(*const (), f32) -> f32>(self: Self, context: Size<In>, calc: impl Trait) -> Rect<Out>` - Converts any `parent`-relative values for Rect into an absolute Rect
- **Add**
  - `fn add(self: Self, rhs: Rect<U>) -> <Self as >::Output`
- **ResolveOrZero**
  - `fn resolve_or_zero<impl Fn(*const (), f32) -> f32>(self: Self, context: Option<f32>, calc: impl Trait) -> Rect<Out>` - Converts any `parent`-relative values for Rect into an absolute Rect
- **FromPercent**
  - `fn from_percent<Input>(percent: Input) -> Self`



## taffy::geometry::Size

*Struct*

The width and height of a [`Rect`]

**Generic Parameters:**
- T

**Fields:**
- `width: T` - The x extent of the rectangle
- `height: T` - The y extent of the rectangle

**Methods:**

- `fn fit_content(argument: LengthPercentage) -> Self` - Returns a Size where with width and height set to the same `fit-content(…)` value
- `fn zero() -> Self` - Returns a Size where both the width and height values are the zero value of the contained type
- `fn unwrap_or(self: Self, alt: Size<T>) -> Size<T>` - Performs Option::unwrap_or on each component separately
- `fn or(self: Self, alt: Size<Option<T>>) -> Size<Option<T>>` - Performs Option::or on each component separately
- `fn both_axis_defined(self: &Self) -> bool` - Return true if both components are Some, else false.
- `fn from_lengths(width: f32, height: f32) -> Self` - Generates a [`Size<Dimension>`] using length values
- `fn from_percent(width: f32, height: f32) -> Self` - Generates a [`Size<Dimension>`] using percentage values
- `fn max_content() -> Self` - Returns a Size where both the width and height values are the max_content value of the contained type
- `fn into_options(self: Self) -> Size<Option<f32>>` - Convert `Size<AvailableSpace>` into `Size<Option<f32>>`
- `fn maybe_set(self: Self, value: Size<Option<f32>>) -> Size<AvailableSpace>` - If passed value is Some then return AvailableSpace::Definite containing that value, else return self
- `fn f32_max(self: Self, rhs: Size<f32>) -> Size<f32>` - Applies f32_max to each component separately
- `fn f32_min(self: Self, rhs: Size<f32>) -> Size<f32>` - Applies f32_min to each component separately
- `fn has_non_zero_area(self: Self) -> bool` - Return true if both width and height are greater than 0 else false
- `fn percent<Input>(percent_value: Input) -> Self` - Returns a Size where both the width and height values are the constant percent value of the contained type
- `fn min_content() -> Self` - Returns a Size where both the width and height values are the min_content value of the contained type
- `fn map<R, F>(self: Self, f: F) -> Size<R>` - Applies the function `f` to both the width and height
- `fn map_width<F>(self: Self, f: F) -> Size<T>` - Applies the function `f` to the width
- `fn map_height<F>(self: Self, f: F) -> Size<T>` - Applies the function `f` to the height
- `fn zip_map<Other, Ret, Func>(self: Self, other: Size<Other>, f: Func) -> Size<Ret>` - Applies the function `f` to both the width and height
- `fn new(width: f32, height: f32) -> Self` - A [`Size<Option<f32>>`] with `Some(width)` and `Some(height)` as parameters
- `fn from_cross(direction: FlexDirection, value: Option<f32>) -> Self` - Creates a new [`Size<Option<f32>>`] with either the width or height set based on the provided `direction`
- `fn maybe_apply_aspect_ratio(self: Self, aspect_ratio: Option<f32>) -> Size<Option<f32>>` - Applies aspect_ratio (if one is supplied) to the Size:
- `fn get_abs(self: Self, axis: AbsoluteAxis) -> T` - Get either the width or height depending on the AbsoluteAxis passed in
- `fn length<Input>(value: Input) -> Self` - Returns a Size where both the width and height values the same given absolute length
- `fn auto() -> Self` - Returns a Size where both the width and height values are the auto value of the contained type

**Traits:** TaffyMaxContent, TaffyMinContent, Copy, TaffyAuto, Eq, TaffyZero

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: Point<T>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromPercent**
  - `fn from_percent<Input>(percent: Input) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **MaybeMath**
  - `fn maybe_min(self: Self, rhs: Size<In>) -> Size<Out>`
  - `fn maybe_max(self: Self, rhs: Size<In>) -> Size<Out>`
  - `fn maybe_clamp(self: Self, min: Size<In>, max: Size<In>) -> Size<Out>`
  - `fn maybe_add(self: Self, rhs: Size<In>) -> Size<Out>`
  - `fn maybe_sub(self: Self, rhs: Size<In>) -> Size<Out>`
- **Add**
  - `fn add(self: Self, rhs: Size<U>) -> <Self as >::Output`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **MaybeResolve**
  - `fn maybe_resolve<impl Fn(*const (), f32) -> f32>(self: Self, context: Size<In>, calc: impl Trait) -> Size<Out>` - Converts any `parent`-relative values for size into an absolute size
- **ResolveOrZero**
  - `fn resolve_or_zero<impl Fn(*const (), f32) -> f32>(self: Self, context: Size<In>, calc: impl Trait) -> Size<Out>` - Converts any `parent`-relative values for size into an absolute size
- **TaffyFitContent**
  - `fn fit_content(argument: LengthPercentage) -> Self`
- **Sub**
  - `fn sub(self: Self, rhs: Size<U>) -> <Self as >::Output`



