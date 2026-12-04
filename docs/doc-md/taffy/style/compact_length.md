**taffy > style > compact_length**

# Module: style::compact_length

## Contents

**Structs**

- [`CompactLength`](#compactlength) - A representation of a length as a compact 64-bit tagged pointer

---

## taffy::style::compact_length::CompactLength

*Struct*

A representation of a length as a compact 64-bit tagged pointer

**Tuple Struct**: `()`

**Methods:**

- `fn length(val: f32) -> Self` - An absolute length in some abstract units. Users of Taffy may define what they correspond
- `fn percent(val: f32) -> Self` - A percentage length relative to the size of the containing block.
- `fn auto() -> Self` - The dimension should be automatically computed according to algorithm-specific rules
- `fn fr(val: f32) -> Self` - The dimension as a fraction of the total available grid space (`fr` units in CSS)
- `fn min_content() -> Self` - The size should be the "min-content" size.
- `fn max_content() -> Self` - The size should be the "max-content" size.
- `fn fit_content_px(limit: f32) -> Self` - The size should be computed according to the "fit content" formula:
- `fn fit_content_percent(limit: f32) -> Self` - The size should be computed according to the "fit content" formula:
- `fn fit_content_keyword() -> Self` - The size should be computed according to the "fit content" formula:
- `fn stretch() -> Self` - The size should be the "stretch-fit" size: the size the box would take
- `fn content() -> Self` - The size should be an automatic size based on the box's content
- `fn tag(self: Self) -> usize` - Get the primary tag
- `fn value(self: Self) -> f32` - Get the numeric value associated with the `CompactLength`
- `fn is_zero(self: Self) -> bool` - Returns true if the value is 0 px
- `fn is_length_or_percentage(self: Self) -> bool` - Returns true if the value is a length or percentage value
- `fn is_auto(self: Self) -> bool` - Returns true if the value is auto
- `fn is_content(self: Self) -> bool` - Returns true if the value is the content keyword
- `fn is_min_content(self: Self) -> bool` - Returns true if the value is min-content
- `fn is_max_content(self: Self) -> bool` - Returns true if the value is max-content
- `fn is_fit_content(self: Self) -> bool` - Returns true if the value is a fit-content(...) value
- `fn is_sizing_keyword(self: Self) -> bool` - Returns true if the value is min-content, max-content, fit-content, fit-content(...), or stretch
- `fn is_max_or_fit_content(self: Self) -> bool` - Returns true if the value is max-content or a fit-content(...) value
- `fn is_max_content_alike(self: &Self) -> bool` - Returns true if the max track sizing function is `MaxContent`, `FitContent` or `Auto` else false.
- `fn is_min_or_max_content(self: &Self) -> bool` - Returns true if the min track sizing function is `MinContent` or `MaxContent`, else false.
- `fn is_intrinsic(self: Self) -> bool` - Returns true if the value is auto, min-content, max-content, or fit-content(...)
- `fn is_fr(self: Self) -> bool` - Returns true if the value is and fr value
- `fn uses_percentage(self: Self) -> bool` - Whether the track sizing functions depends on the size of the parent node
- `fn resolved_percentage_size<impl Fn(*const (), f32) -> f32>(self: Self, parent_size: f32, calc_resolver: impl Trait) -> Option<f32>` - Resolve percentage values against the passed parent_size, returning Some(value)

**Traits:** TaffyMinContent, Copy, TaffyAuto, TaffyZero, TaffyMaxContent

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromFr**
  - `fn from_fr<Input>(value: Input) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromPercent**
  - `fn from_percent<Input>(value: Input) -> Self`
- **FromLength**
  - `fn from_length<Input>(value: Input) -> Self`
- **TaffyFitContent**
  - `fn fit_content(lp: LengthPercentage) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



