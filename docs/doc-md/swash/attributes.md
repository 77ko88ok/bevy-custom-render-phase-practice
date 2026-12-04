**swash > attributes**

# Module: attributes

## Contents

**Structs**

- [`Attributes`](#attributes) - Primary attributes for font classification: stretch, weight and style.
- [`ObliqueAngle`](#obliqueangle) - Angle of an oblique style in degrees from -90 to 90.
- [`Stretch`](#stretch) - Visual width of a font-- a relative change from the normal aspect
- [`Synthesis`](#synthesis) - Synthesis suggestions for mismatched font attributes.
- [`Weight`](#weight) - Visual weight class of a font on a scale from 1 to 1000.

**Enums**

- [`Style`](#style) - Visual style or 'slope' of a font.

---

## swash::attributes::Attributes

*Struct*

Primary attributes for font classification: stretch, weight and style.

This struct is created by the [`attributes`](FontRef::attributes) method on [`FontRef`].

**Tuple Struct**: `(u32)`

**Methods:**

- `fn new(stretch: Stretch, weight: Weight, style: Style) -> Self` - Creates new font attributes from the specified stretch, weight and
- `fn from_font<'a>(font: &FontRef<'a>) -> Self` - Extracts the attributes from the specified font.
- `fn stretch(self: &Self) -> Stretch` - Returns the stretch attribute.
- `fn weight(self: &Self) -> Weight` - Returns the weight attribute.
- `fn style(self: &Self) -> Style` - Returns the style attribute.
- `fn parts(self: &Self) -> (Stretch, Weight, Style)` - Returns a tuple containing all attributes.
- `fn has_variations(self: &Self) -> bool` - Returns true if the font has variations corresponding to primary
- `fn has_stretch_variation(self: &Self) -> bool` - Returns true if the font has a variation for the stretch attribute.
- `fn has_weight_variation(self: &Self) -> bool` - Returns true if the font has a variation for the weight attribute.
- `fn has_oblique_variation(self: &Self) -> bool` - Returns true if the font has a variation for the oblique style
- `fn has_italic_variation(self: &Self) -> bool` - Returns true if the font has a variation for the italic style
- `fn synthesize(self: &Self, requested: Attributes) -> Synthesis` - Returns a synthesis analysis based on the requested attributes with

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(w: Weight) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(parts: (Stretch, Weight, Style)) -> Self`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(s: Stretch) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(_: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **From**
  - `fn from(s: Style) -> Self`



## swash::attributes::ObliqueAngle

*Struct*

Angle of an oblique style in degrees from -90 to 90.

**Tuple Struct**: `()`

**Methods:**

- `fn from_degrees(degrees: f32) -> Self` - Creates a new oblique angle from degrees.
- `fn from_radians(radians: f32) -> Self` - Creates a new oblique angle from radians.
- `fn from_gradians(gradians: f32) -> Self` - Creates a new oblique angle from gradians.
- `fn from_turns(turns: f32) -> Self` - Creates a new oblique angle from turns.
- `fn to_degrees(self: Self) -> f32` - Returns the oblique angle in degrees.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## swash::attributes::Stretch

*Struct*

Visual width of a font-- a relative change from the normal aspect
ratio.

**Tuple Struct**: `()`

**Methods:**

- `fn from_percentage(percentage: f32) -> Self` - Creates a stretch attribute from a percentage. The value will be
- `fn to_percentage(self: Self) -> f32` - Converts the stretch value to a percentage.
- `fn is_normal(self: Self) -> bool` - Returns true if the stretch is normal.
- `fn is_condensed(self: Self) -> bool` - Returns true if the stretch is condensed (less than normal).
- `fn is_expanded(self: Self) -> bool` - Returns true if the stretch is expanded (greater than normal).
- `fn parse(s: &str) -> Option<Self>` - Parses the stretch from a CSS style keyword or a percentage value.
- `fn raw(self: Self) -> u16` - Returns the raw value of the stretch attribute.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## swash::attributes::Style

*Enum*

Visual style or 'slope' of a font.

**Variants:**
- `Normal`
- `Italic`
- `Oblique(ObliqueAngle)`

**Methods:**

- `fn parse(s: &str) -> Option<Self>` - Parses a style from a CSS style value.
- `fn from_degrees(degrees: f32) -> Self` - Creates a new oblique style with the specified angle
- `fn to_degrees(self: Self) -> f32` - Returns the angle of the style in degrees.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::attributes::Synthesis

*Struct*

Synthesis suggestions for mismatched font attributes.

This is generated by the [`synthesize`](Attributes::synthesize) method on
[`Attributes`].

**Methods:**

- `fn any(self: &Self) -> bool` - Returns true if any synthesis suggestions are available.
- `fn variations(self: &Self) -> &[Setting<f32>]` - Returns the variations that should be applied to match the requested
- `fn embolden(self: &Self) -> bool` - Returns true if the scaler should apply a faux bold.
- `fn skew(self: &Self) -> Option<f32>` - Returns a skew angle for faux italic/oblique, if requested.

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



## swash::attributes::Weight

*Struct*

Visual weight class of a font on a scale from 1 to 1000.

**Tuple Struct**: `(u16)`

**Methods:**

- `fn parse(s: &str) -> Option<Self>` - Parses a CSS style font weight attribute.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



