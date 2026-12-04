**taffy > style > dimension**

# Module: style::dimension

## Contents

**Structs**

- [`Dimension`](#dimension) - A unit of linear measurement
- [`LengthPercentage`](#lengthpercentage) - A unit of linear measurement
- [`LengthPercentageAuto`](#lengthpercentageauto) - A unit of linear measurement

**Enums**

- [`ExpandedDimension`](#expandeddimension) - The expanded, non-compact representation of a [`Dimension`].
- [`ExpandedLengthPercentage`](#expandedlengthpercentage) - The expanded, non-compact representation of a [`LengthPercentage`].
- [`ExpandedLengthPercentageAuto`](#expandedlengthpercentageauto) - The expanded, non-compact representation of a [`LengthPercentageAuto`].

---

## taffy::style::dimension::Dimension

*Struct*

A unit of linear measurement

This is commonly combined with [`Rect`], [`Point`](crate::geometry::Point) and [`Size<T>`](crate::geometry::Size).

**Tuple Struct**: `()`

**Methods:**

- `fn length(val: f32) -> Self` - An absolute length in some abstract units. Users of Taffy may define what they correspond
- `fn percent(val: f32) -> Self` - A percentage length relative to the size of the containing block.
- `fn auto() -> Self` - The dimension should be automatically computed according to algorithm-specific rules
- `fn min_content() -> Self` - The size should be the "min-content" size.
- `fn max_content() -> Self` - The size should be the "max-content" size.
- `fn fit_content() -> Self` - The size should be computed according to the "fit content" formula:
- `fn fit_content_px(limit: f32) -> Self` - The size should be computed according to the "fit content" formula:
- `fn stretch() -> Self` - The size should be the "stretch-fit" size: the size the box would take
- `fn content() -> Self` - The size should be an automatic size based on the box's content
- `fn fit_content_percent(limit: f32) -> Self` - The size should be computed according to the "fit content" formula:
- `fn from_raw(val: CompactLength) -> Self` - Create a LengthPercentageAuto from a raw `CompactLength`.
- `fn into_raw(self: Self) -> CompactLength` - Get the underlying `CompactLength` representation of the value
- `fn into_option(self: Self) -> Option<f32>` - Get Length value if value is Length variant
- `fn is_auto(self: Self) -> bool` - Returns true if value is Auto
- `fn is_sizing_keyword(self: Self) -> bool` - Returns true if value is min-content, max-content, fit-content, fit-content(...), or stretch
- `fn is_stretch(self: Self) -> bool` - Returns true if value is the stretch keyword
- `fn is_content(self: Self) -> bool` - Returns true if value is the content keyword
- `fn tag(self: Self) -> usize` - Get the raw `CompactLength` tag
- `fn value(self: Self) -> f32` - Get the raw `CompactLength` value for non-calc variants that have a numeric parameter
- `fn expand(self: Self) -> ExpandedDimension` - Expand the compact representation into an [`ExpandedDimension`] enum.

**Traits:** TaffyZero, Copy, TaffyAuto

**Trait Implementations:**

- **FromPercent**
  - `fn from_percent<Input>(value: Input) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ResolveOrZero**
  - `fn resolve_or_zero<impl Fn(*const (), f32) -> f32>(self: Self, context: Option<f32>, calc: impl Trait) -> f32` - Will return a default value of result is evaluated to `None`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(input: LengthPercentage) -> Self`
- **From**
  - `fn from(input: LengthPercentageAuto) -> Self`
- **MaybeResolve**
  - `fn maybe_resolve<impl Fn(*const (), f32) -> f32>(self: Self, context: Option<f32>, calc: impl Trait) -> Option<f32>` - Converts the given [`Dimension`] into an absolute length
- **From**
  - `fn from(value: ExpandedDimension) -> Self`



## taffy::style::dimension::ExpandedDimension

*Enum*

The expanded, non-compact representation of a [`Dimension`].

Obtained via [`Dimension::expand`]. Can be converted back into a [`Dimension`] using the
[`From`] implementation.

**Variants:**
- `Length(f32)` - An absolute length (see [`Dimension::length`])
- `Percent(f32)` - A percentage length (see [`Dimension::percent`])
- `Auto` - The automatic keyword (see [`Dimension::auto`])
- `MinContent` - The `min-content` keyword (see [`Dimension::min_content`])
- `MaxContent` - The `max-content` keyword (see [`Dimension::max_content`])
- `FitContentPx(f32)` - A `fit-content(...)` value with a length limit (see [`Dimension::fit_content_px`])
- `FitContentPercent(f32)` - A `fit-content(...)` value with a percentage limit (see [`Dimension::fit_content_percent`])
- `FitContent` - The `fit-content` keyword with no limit (see [`Dimension::fit_content`])
- `Stretch` - The `stretch` keyword (see [`Dimension::stretch`])
- `Content` - The `content` keyword (see [`Dimension::content`])

**Traits:** Copy

**Trait Implementations:**

- **From**
  - `fn from(value: Dimension) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::dimension::ExpandedLengthPercentage

*Enum*

The expanded, non-compact representation of a [`LengthPercentage`].

Obtained via [`LengthPercentage::expand`]. Can be converted back into a [`LengthPercentage`]
using the [`From`] implementation.

**Variants:**
- `Length(f32)` - An absolute length (see [`LengthPercentage::length`])
- `Percent(f32)` - A percentage length (see [`LengthPercentage::percent`])

**Traits:** Copy

**Trait Implementations:**

- **From**
  - `fn from(value: LengthPercentage) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::dimension::ExpandedLengthPercentageAuto

*Enum*

The expanded, non-compact representation of a [`LengthPercentageAuto`].

Obtained via [`LengthPercentageAuto::expand`]. Can be converted back into a
[`LengthPercentageAuto`] using the [`From`] implementation.

**Variants:**
- `Length(f32)` - An absolute length (see [`LengthPercentageAuto::length`])
- `Percent(f32)` - A percentage length (see [`LengthPercentageAuto::percent`])
- `Auto` - The automatic keyword (see [`LengthPercentageAuto::auto`])

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: LengthPercentageAuto) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## taffy::style::dimension::LengthPercentage

*Struct*

A unit of linear measurement

This is commonly combined with [`Rect`], [`Point`](crate::geometry::Point) and [`Size<T>`](crate::geometry::Size).

**Tuple Struct**: `()`

**Methods:**

- `fn length(val: f32) -> Self` - An absolute length in some abstract units. Users of Taffy may define what they correspond
- `fn percent(val: f32) -> Self` - A percentage length relative to the size of the containing block.
- `fn from_raw(val: CompactLength) -> Self` - Create a LengthPercentage from a raw `CompactLength`.
- `fn into_raw(self: Self) -> CompactLength` - Get the underlying `CompactLength` representation of the value
- `fn expand(self: Self) -> ExpandedLengthPercentage` - Expand the compact representation into an [`ExpandedLengthPercentage`] enum.

**Traits:** TaffyZero, Copy

**Trait Implementations:**

- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **From**
  - `fn from(value: ExpandedLengthPercentage) -> Self`
- **ResolveOrZero**
  - `fn resolve_or_zero<impl Fn(*const (), f32) -> f32>(self: Self, context: Option<f32>, calc: impl Trait) -> f32` - Will return a default value of result is evaluated to `None`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **MaybeResolve**
  - `fn maybe_resolve<impl Fn(*const (), f32) -> f32>(self: Self, context: Option<f32>, calc: impl Trait) -> Option<f32>` - Converts the given [`LengthPercentage`] into an absolute length
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromPercent**
  - `fn from_percent<Input>(value: Input) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## taffy::style::dimension::LengthPercentageAuto

*Struct*

A unit of linear measurement

This is commonly combined with [`Rect`], [`Point`](crate::geometry::Point) and [`Size<T>`](crate::geometry::Size).

**Tuple Struct**: `()`

**Methods:**

- `fn length(val: f32) -> Self` - An absolute length in some abstract units. Users of Taffy may define what they correspond
- `fn percent(val: f32) -> Self` - A percentage length relative to the size of the containing block.
- `fn auto() -> Self` - The dimension should be automatically computed according to algorithm-specific rules
- `fn from_raw(val: CompactLength) -> Self` - Create a LengthPercentageAuto from a raw `CompactLength`.
- `fn into_raw(self: Self) -> CompactLength` - Get the underlying `CompactLength` representation of the value
- `fn resolve_to_option<impl Fn(*const (), f32) -> f32>(self: Self, context: f32, calc_resolver: impl Trait) -> Option<f32>` - Returns:
- `fn is_auto(self: Self) -> bool` - Returns true if value is LengthPercentageAuto::Auto
- `fn expand(self: Self) -> ExpandedLengthPercentageAuto` - Expand the compact representation into an [`ExpandedLengthPercentageAuto`] enum.

**Traits:** Copy, TaffyAuto, TaffyZero

**Trait Implementations:**

- **From**
  - `fn from(input: LengthPercentage) -> Self`
- **From**
  - `fn from(value: ExpandedLengthPercentageAuto) -> Self`
- **ResolveOrZero**
  - `fn resolve_or_zero<impl Fn(*const (), f32) -> f32>(self: Self, context: Option<f32>, calc: impl Trait) -> f32` - Will return a default value of result is evaluated to `None`
- **FromPercent**
  - `fn from_percent<Input>(value: Input) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **MaybeResolve**
  - `fn maybe_resolve<impl Fn(*const (), f32) -> f32>(self: Self, context: Option<f32>, calc: impl Trait) -> Option<f32>` - Converts the given [`LengthPercentageAuto`] into an absolute length
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



