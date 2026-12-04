**read_fonts > model > font > instance**

# Module: model::font::instance

## Contents

**Structs**

- [`FontFeatureVariations`](#fontfeaturevariations) - Feature variation selections for the layout tables.
- [`FontInstance`](#fontinstance) - A specific instance of a font, with a size and variation settings.
- [`FontInstanceBuilder`](#fontinstancebuilder) - Builder for configuring a font instance.
- [`FontVariation`](#fontvariation) - A variation setting for a font instance.

**Type Aliases**

- [`NormalizedCoord`](#normalizedcoord) - A normalized variation coordinate in 2.14 fixed point in the range

---

## read_fonts::model::font::instance::FontFeatureVariations

*Struct*

Feature variation selections for the layout tables.

**Methods:**

- `fn gsub(self: &Self) -> Option<u32>` - Returns the selected feature variation index for the GSUB table, if any.
- `fn gpos(self: &Self) -> Option<u32>` - Returns the selected feature variation index for the GPOS table, if any.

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



## read_fonts::model::font::instance::FontInstance

*Struct*

A specific instance of a font, with a size and variation settings.

**Methods:**

- `fn builder(font: &Font) -> FontInstanceBuilder` - Returns a builder for configuring a font instance from the given font.
- `fn font(self: &Self) -> &Font` - Returns the font for this instance.
- `fn size(self: &Self) -> Option<f32>` - Returns the size of the font instance, in pixels per em.
- `fn normalized_coords(self: &Self) -> &[NormalizedCoord]` - Returns the normalized variation coordinates for this font instance.
- `fn feature_variations(self: &Self) -> FontFeatureVariations` - Returns the selected feature variations for this font instance.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &Font`



## read_fonts::model::font::instance::FontInstanceBuilder

*Struct*

Builder for configuring a font instance.

**Methods:**

- `fn size(self: Self, size: Option<f32>) -> Self` - Sets the size for the font instance, in pixels per em.
- `fn variations<V>(self: Self, variations: V) -> Self` - Sets the variations for the font instance from an unordered sequence of
- `fn normalized_coords<impl IntoIterator<Item = NormalizedCoord>>(self: Self, coords: impl Trait) -> Self` - Sets the variations for the font instance from an ordered sequence
- `fn named_instance(self: Self, index: usize) -> Self` - Sets the variations for the font instance from a named instance.
- `fn named_instance_with_overrides<V>(self: Self, index: usize, overrides: V) -> Self` - Sets the variations for the font instance from a named instance, with
- `fn build(self: Self) -> FontInstance` - Builds the font instance.



## read_fonts::model::font::instance::FontVariation

*Struct*

A variation setting for a font instance.

The tag identifies the axis, and the value is the desired value for that
axis in user space.

**Fields:**
- `tag: types::Tag` - The tag that identifies the axis.
- `value: f32` - The value for the axis in user space.

**Methods:**

- `fn new(tag: Tag, value: f32) -> Self` - Creates a new font variation with the given tag and value.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: (Tag, f32)) -> Self`
- **From**
  - `fn from(value: &(&str, f32)) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: &(Tag, f32)) -> Self`
- **From**
  - `fn from(value: &FontVariation) -> Self`
- **From**
  - `fn from(value: (&str, f32)) -> Self`



## read_fonts::model::font::instance::NormalizedCoord

*Type Alias*: `types::F2Dot14`

A normalized variation coordinate in 2.14 fixed point in the range
[-1.0, 1.0].



