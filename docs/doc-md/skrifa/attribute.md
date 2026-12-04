**skrifa > attribute**

# Module: attribute

## Contents

**Structs**

- [`Attributes`](#attributes) - Stretch, style and weight attributes of a font.
- [`Stretch`](#stretch) - Visual width of a font-- a relative change from the normal aspect
- [`Weight`](#weight) - Visual weight class of a font, typically on a scale from 1.0 to 1000.0.

**Enums**

- [`Style`](#style) - Visual style or 'slope' of a font.

---

## skrifa::attribute::Attributes

*Struct*

Stretch, style and weight attributes of a font.

Variable fonts may contain axes that modify these attributes. The
[new](Self::new) method on this type returns values for the default
instance.

These are derived from values in the
[OS/2](https://learn.microsoft.com/en-us/typography/opentype/spec/os2) if
available. Otherwise, they are retrieved from the
[head](https://learn.microsoft.com/en-us/typography/opentype/spec/head)
table.

**Fields:**
- `stretch: Stretch`
- `style: Style`
- `weight: Weight`

**Methods:**

- `fn new(font: &FontRef) -> Self` - Extracts the stretch, style and weight attributes for the default

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## skrifa::attribute::Stretch

*Struct*

Visual width of a font-- a relative change from the normal aspect
ratio, typically in the range 0.5 to 2.0.

In variable fonts, this can be controlled with the `wdth` axis.

See <https://fonts.google.com/knowledge/glossary/width>

**Tuple Struct**: `()`

**Methods:**

- `fn new(ratio: f32) -> Self` - Creates a new stretch attribute with the given ratio.
- `fn ratio(self: Self) -> f32` - Returns the stretch attribute as a ratio.
- `fn percentage(self: Self) -> f32` - Returns the stretch attribute as a percentage value.

**Traits:** Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## skrifa::attribute::Style

*Enum*

Visual style or 'slope' of a font.

In variable fonts, this can be controlled with the `ital`
and `slnt` axes for italic and oblique styles, respectively.

See <https://fonts.google.com/knowledge/glossary/style>

**Variants:**
- `Normal` - An upright or "roman" style.
- `Italic` - Generally a slanted style, originally based on semi-cursive forms.
- `Oblique(Option<f32>)` - Oblique (or slanted) style with an optional angle in degrees,

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::attribute::Weight

*Struct*

Visual weight class of a font, typically on a scale from 1.0 to 1000.0.

In variable fonts, this can be controlled with the `wght` axis.

See <https://fonts.google.com/knowledge/glossary/weight>

**Tuple Struct**: `()`

**Methods:**

- `fn new(weight: f32) -> Self` - Creates a new weight attribute with the given value.
- `fn value(self: Self) -> f32` - Returns the underlying weight value.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



