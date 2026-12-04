**swash > shape**

# Module: shape

## Contents

**Modules**

- [`cluster`](#cluster) - Glyph cluster modeling-- output from the shaper.

**Structs**

- [`ShapeContext`](#shapecontext) - Context that manages caches and transient buffers for shaping.
- [`Shaper`](#shaper) - Maps character clusters to positioned glyph clusters according to
- [`ShaperBuilder`](#shaperbuilder) - Builder for configuring a shaper.

**Enums**

- [`Direction`](#direction) - Text direction.

---

## swash::shape::Direction

*Enum*

Text direction.

**Variants:**
- `LeftToRight`
- `RightToLeft`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## swash::shape::ShapeContext

*Struct*

Context that manages caches and transient buffers for shaping.

See the module level [documentation](index.html#building-the-shaper) for detail.

**Methods:**

- `fn new() -> Self` - Creates a new shaping context.
- `fn with_max_entries(max_entries: usize) -> Self` - Creates a new shaping context with the specified maximum number of
- `fn builder<'a, impl Into<FontRef<'a>>>(self: &'a  mut Self, font: impl Trait) -> ShaperBuilder<'a>` - Creates a new builder for constructing a shaper with this context
- `fn builder_with_id<'a, impl Into<FontRef<'a>>>(self: &'a  mut Self, font: impl Trait, id: [u64; 2]) -> ShaperBuilder<'a>` - Creates a new builder for constructing a shaper with this context

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## swash::shape::Shaper

*Struct*

Maps character clusters to positioned glyph clusters according to
typographic rules and features.

See the module level [documentation](index.html#feeding-the-shaper) for detail.

**Generic Parameters:**
- 'a

**Methods:**

- `fn add_cluster(self: & mut Self, cluster: &CharCluster)` - Adds a character cluster to the shaper.
- `fn add_str(self: & mut Self, s: &str)` - Adds a string to the shaper.
- `fn normalized_coords(self: &Self) -> &[NormalizedCoord]` - Returns the current normalized variation coordinates in use by the
- `fn metrics(self: &Self) -> Metrics` - Returns the current font metrics in use by the shaper.
- `fn shape_with<impl FnMut(&GlyphCluster)>(self: Self, f: impl Trait)` - Shapes the text and invokes the specified closure with each



## swash::shape::ShaperBuilder

*Struct*

Builder for configuring a shaper.

See the module level [documentation](index.html#building-the-shaper) for more detail.

**Generic Parameters:**
- 'a

**Methods:**

- `fn script(self: Self, script: Script) -> Self` - Specifies the script. The default value is [`Script::Latin`].
- `fn language(self: Self, language: Option<Language>) -> Self` - Specifies the language. The default value is `None`.
- `fn direction(self: Self, direction: Direction) -> Self` - Specifies the text direction. The default value is [`Direction::LeftToRight`].
- `fn size(self: Self, ppem: f32) -> Self` - Specifies the font size in pixels per em. The default value is `0`
- `fn features<I>(self: Self, settings: I) -> Self` - Adds feature settings to the shaper.
- `fn variations<I>(self: Self, settings: I) -> Self` - Adds variation settings to the shaper.
- `fn normalized_coords<I>(self: Self, coords: I) -> Self` - Specifies the variation settings in terms of normalized coordinates.
- `fn insert_dotted_circles(self: Self, yes: bool) -> Self` - Specifies whether to insert dotted circles for broken clusters. The
- `fn retain_ignorables(self: Self, yes: bool) -> Self` - Specifies whether characters defined as default ignorable should be
- `fn build(self: Self) -> Shaper<'a>` - Builds a shaper for the current configuration.



## Module: cluster

Glyph cluster modeling-- output from the shaper.



