**swash > variation**

# Module: variation

## Contents

**Structs**

- [`Instance`](#instance) - Named instance in a variable font.
- [`Instances`](#instances) - Iterator over a collection of named variation instances.
- [`Variation`](#variation) - Axis of variation in a variable font.
- [`Variations`](#variations) - Iterator over a collection of font variations.
- [`VariationsProxy`](#variationsproxy) - Proxy for rematerializing variations collections.

---

## swash::variation::Instance

*Struct*

Named instance in a variable font.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the index of the instance.
- `fn name_id(self: &Self) -> StringId` - Returns the name identifier for the instance.
- `fn name(self: &Self, language: Option<&str>) -> Option<LocalizedString<'a>>` - Returns the name for the instance, optionally for a
- `fn postscript_name_id(self: &Self) -> Option<StringId>` - Returns the PostScript name identifier for the instance.
- `fn postscript_name(self: &Self, language: Option<&str>) -> Option<LocalizedString<'a>>` - Returns the PostScript name for the instance, optionally for a
- `fn values(self: &Self) -> impl Trait` - Returns an iterator over the variation values of the instance.
- `fn normalized_coords(self: &Self) -> impl Trait` - Returns an iterator over the normalized coordinates for the instance.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::variation::Instances

*Struct*

Iterator over a collection of named variation instances.

**Generic Parameters:**
- 'a

**Methods:**

- `fn find_by_name(self: &Self, name: &str) -> Option<Instance<'a>>` - Searches for an instance with the specified name.
- `fn find_by_postscript_name(self: &Self, name: &str) -> Option<Instance<'a>>` - Searches for an instance with the specified PostScript name.

**Traits:** Copy

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::variation::Variation

*Struct*

Axis of variation in a variable font.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the index of the variation.
- `fn tag(self: &Self) -> Tag` - Returns the tag that identifies the variation.
- `fn name_id(self: &Self) -> StringId` - Returns the name identifier for the variation.
- `fn name(self: &Self, language: Option<&str>) -> Option<LocalizedString<'a>>` - Returns the name for the variation, optionally for a
- `fn is_hidden(self: &Self) -> bool` - Returns true if the variation should be hidden from users.
- `fn min_value(self: &Self) -> f32` - Returns the minimum value of the variation.
- `fn max_value(self: &Self) -> f32` - Returns the maximum value of the variation.
- `fn default_value(self: &Self) -> f32` - Returns the default value of the variation.
- `fn normalize(self: &Self, value: f32) -> NormalizedCoord` - Computes a normalized coordinate for the specified value.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::variation::Variations

*Struct*

Iterator over a collection of font variations.

**Generic Parameters:**
- 'a

**Methods:**

- `fn find_by_tag(self: &Self, tag: Tag) -> Option<Variation<'a>>` - Searches for a variation with the specified tag.
- `fn normalized_coords<I>(self: &Self, settings: I) -> impl Trait` - Returns an iterator over the set of normalized coordinates

**Traits:** Copy

**Trait Implementations:**

- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



## swash::variation::VariationsProxy

*Struct*

Proxy for rematerializing variations collections.

**Methods:**

- `fn from_font(font: &FontRef) -> Self` - Creates a variations proxy from the specified font.
- `fn materialize<'a>(self: &Self, font: &FontRef<'a>) -> Variations<'a>` - Materializes variations from the specified font. This proxy must have

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



