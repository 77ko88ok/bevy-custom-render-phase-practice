**parlance > font**

# Module: font

## Contents

**Structs**

- [`FontWeight`](#fontweight) - Visual weight class of a font, typically on a scale from 1.0 to 1000.0.
- [`FontWidth`](#fontwidth) - Visual width of a font — a relative change from the normal aspect ratio, typically in the

**Enums**

- [`FontStyle`](#fontstyle) - Visual style or “slope” of a font.

---

## parlance::font::FontStyle

*Enum*

Visual style or “slope” of a font.

In variable fonts, this can be controlled with the `ital` and `slnt` axes for italic and
oblique styles, respectively.

In CSS, this corresponds to the `font-style` property:
<https://www.w3.org/TR/css-fonts-4/#font-style-prop>.

**Variants:**
- `Normal` - An upright or "roman" style.
- `Italic` - Generally a slanted style, originally based on semi-cursive forms.
- `Oblique(Option<f32>)` - `oblique` with an optional angle in degrees.

**Methods:**

- `fn parse_css(s: &str) -> Option<Self>` - Parses a CSS `font-style` value.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parlance::font::FontWeight

*Struct*

Visual weight class of a font, typically on a scale from 1.0 to 1000.0.

The default value is [`FontWeight::NORMAL`] or `400.0`.

In variable fonts, this can be controlled with the `wght` axis. This uses an `f32` so that it
can represent the full range of values possible with variable fonts.

See <https://fonts.google.com/knowledge/glossary/weight>.

In CSS, this corresponds to the `font-weight` property:
<https://www.w3.org/TR/css-fonts-4/#font-weight-prop>.

**Tuple Struct**: `()`

**Methods:**

- `fn new(weight: f32) -> Self` - Creates a new weight value.
- `fn value(self: Self) -> f32` - Returns the underlying weight value.
- `fn parse_css(s: &str) -> Option<Self>` - Parses a CSS `font-weight` value.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parlance::font::FontWidth

*Struct*

Visual width of a font — a relative change from the normal aspect ratio, typically in the
range `0.5` to `2.0`.

The default value is [`FontWidth::NORMAL`] or `1.0`.

In variable fonts, this can be controlled with the `wdth` axis. This uses an `f32` so that it
can represent the same range of values as the `wdth` axis.

In Open Type, the `u16` `usWidthClass` field has 9 values, from 1-9, which doesn't allow for
the wide range of values possible with variable fonts.
See <https://learn.microsoft.com/en-us/typography/opentype/spec/os2#uswidthclass>.

See <https://fonts.google.com/knowledge/glossary/width>.

In CSS, this corresponds to the `font-width` property:
<https://www.w3.org/TR/css-fonts-4/#font-width-prop>.

**Tuple Struct**: `()`

**Methods:**

- `fn from_ratio(ratio: f32) -> Self` - Creates a new width value with the given ratio.
- `fn from_percentage(percentage: f32) -> Self` - Creates a width value from a percentage.
- `fn ratio(self: Self) -> f32` - Returns the width value as a ratio, with `1.0` being normal width.
- `fn percentage(self: Self) -> f32` - Returns the width value as a percentage.
- `fn is_normal(self: Self) -> bool` - Returns `true` if the width is normal.
- `fn is_condensed(self: Self) -> bool` - Returns `true` if the width is condensed (less than normal).
- `fn is_expanded(self: Self) -> bool` - Returns `true` if the width is expanded (greater than normal).
- `fn parse_css(s: &str) -> Option<Self>` - Parses a CSS `font-width` / `font-stretch` value.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



