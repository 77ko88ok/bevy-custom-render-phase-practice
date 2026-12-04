**skrifa > outline > autohint > metrics**

# Module: outline::autohint::metrics

## Contents

**Structs**

- [`Scale`](#scale) - Captures scaling parameters which may be modified during metrics
- [`ScaleFlags`](#scaleflags) - Flags that define how scaling and hinting is applied.
- [`ScaledAxisMetrics`](#scaledaxismetrics) - Scaled metrics for a single axis.
- [`ScaledStyleMetrics`](#scaledstylemetrics) - Scaled metrics for a single style and script.
- [`ScaledWidth`](#scaledwidth) - A scaled stem width.
- [`UnscaledAxisMetrics`](#unscaledaxismetrics) - Unscaled metrics for a single axis.
- [`UnscaledStyleMetrics`](#unscaledstylemetrics) - Unscaled metrics for a single style and script.
- [`WidthMetrics`](#widthmetrics) - Metrics for the set of stems along a single axis.

---

## skrifa::outline::autohint::metrics::Scale

*Struct*

Captures scaling parameters which may be modified during metrics
computation.

**Fields:**
- `flags: ScaleFlags` - Flags that determine hinting functionality.
- `x_scale: i32` - Font unit to 26.6 scale in the X direction.
- `y_scale: i32` - Font unit to 26.6 scale in the Y direction.
- `x_delta: i32` - In 1/64 device pixels.
- `y_delta: i32` - In 1/64 device pixels.
- `size: f32` - Font size in pixels per em.
- `units_per_em: i32` - From the source font.

**Methods:**

- `fn new(size: f32, units_per_em: i32, font_style: Style, target: Target, group: ScriptGroup) -> Self` - Create initial scaling parameters from metrics and hinting target.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::autohint::metrics::ScaleFlags

*Struct*

Flags that define how scaling and hinting is applied.

**Tuple Struct**: `()`

**Methods:**

- `fn from_bits_truncate(bits: u32) -> Self` - Creates new flags, truncating the given bits to valid values.
- `fn to_bits(self: Self) -> u32` - Returns the underlying flag bits.
- `fn contains(self: Self, other: Self) -> bool` - Returns true if `self` contains all flags in `other`.
- `fn intersects(self: Self, other: Self) -> bool` - Returns true if `self` contains any flags in `other`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Self)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Self) -> <Self as >::Output`
- **Not**
  - `fn not(self: Self) -> <Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## skrifa::outline::autohint::metrics::ScaledAxisMetrics

*Struct*

Scaled metrics for a single axis.

**Fields:**
- `dim: super::topo::Dimension` - The dimension of this axis.
- `scale: i32` - Font unit to 26.6 scale in the axis direction.
- `delta: i32` - 1/64 pixel delta in the axis direction.
- `width_metrics: WidthMetrics` - The scaled width metrics.

**Methods:**

- `fn widths(self: &Self) -> &[ScaledWidth]` - Returns the set of scaled widths.
- `fn blues(self: &Self) -> &[ScaledBlue]` - Returns the set of scaled blues.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::outline::autohint::metrics::ScaledStyleMetrics

*Struct*

Scaled metrics for a single style and script.

**Fields:**
- `scale: Scale` - Multidimensional scaling factors and deltas.

**Methods:**

- `fn horizontal_metrics(self: &Self) -> &ScaledAxisMetrics` - Returns unscaled metrics for the horizontal axis.
- `fn vertical_metrics(self: &Self) -> &ScaledAxisMetrics` - Returns unscaled metrics for the vertical axis.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::outline::autohint::metrics::ScaledWidth

*Struct*

A scaled stem width.

**Fields:**
- `scaled: i32` - Width after applying scale.
- `fitted: i32` - Grid-fitted width.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## skrifa::outline::autohint::metrics::UnscaledAxisMetrics

*Struct*

Unscaled metrics for a single axis.

This is the union of the Latin and CJK axis records.

See <https://gitlab.freedesktop.org/freetype/freetype/-/blob/57617782464411201ce7bbc93b086c1b4d7d84a5/src/autofit/aflatin.h#L88>
and <https://gitlab.freedesktop.org/freetype/freetype/-/blob/57617782464411201ce7bbc93b086c1b4d7d84a5/src/autofit/afcjk.h#L73>

**Fields:**
- `dim: super::topo::Dimension` - The dimension of this axis.
- `width_metrics: WidthMetrics` - The unscaled width metrics for the axis.

**Methods:**

- `fn widths(self: &Self) -> &[i32]` - Returns the set of unscaled widths.
- `fn blues(self: &Self) -> &[UnscaledBlue]` - Returns the set of unscaled blues.
- `fn max_width(self: &Self) -> Option<i32>` - Returns the largest width, if any.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::autohint::metrics::UnscaledStyleMetrics

*Struct*

Unscaled metrics for a single style and script.

**Fields:**
- `digits_have_same_width: bool` - Monospaced digits?

**Methods:**

- `fn new(font: &FontRef, coords: &[NormalizedCoord], style: &StyleClass) -> Self` - Creates a set of metrics for the given font, normalized coordinates
- `fn scale(self: &Self, scale: Scale) -> ScaledStyleMetrics` - Applies the given scale to this set of style metrics.
- `fn style_class(self: &Self) -> &'static StyleClass` - Returns the associated style class.
- `fn horizontal_metrics(self: &Self) -> &UnscaledAxisMetrics` - Returns unscaled metrics for the horizontal axis.
- `fn vertical_metrics(self: &Self) -> &UnscaledAxisMetrics` - Returns unscaled metrics for the vertical axis.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## skrifa::outline::autohint::metrics::WidthMetrics

*Struct*

Metrics for the set of stems along a single axis.

**Fields:**
- `edge_distance_threshold: i32` - Used for creating edges.
- `standard_width: i32` - Default stem thickness.
- `is_extra_light: bool` - Is standard width very light?

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



