**swash > shape > cluster**

# Module: shape::cluster

## Contents

**Structs**

- [`Glyph`](#glyph) - Glyph identifier and positioning information as a result of shaping.
- [`GlyphCluster`](#glyphcluster) - Collection of glyphs and associated metadata corresponding to one or
- [`GlyphInfo`](#glyphinfo) - Information for a glyph.

---

## swash::shape::cluster::Glyph

*Struct*

Glyph identifier and positioning information as a result of shaping.

**Fields:**
- `id: crate::GlyphId` - Glyph identifier.
- `info: GlyphInfo` - Glyph flags.
- `x: f32` - Horizontal offset.
- `y: f32` - Vertical offset.
- `advance: f32` - Advance width or height.
- `data: crate::text::cluster::UserData` - Arbitrary user data.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## swash::shape::cluster::GlyphCluster

*Struct*

Collection of glyphs and associated metadata corresponding to one or
more source clusters.

**Generic Parameters:**
- 'a

**Fields:**
- `source: crate::text::cluster::SourceRange` - Full source range of the cluster in original units supplied to the
- `info: crate::text::cluster::ClusterInfo` - Information about the textual content of the cluster.
- `glyphs: &'a [Glyph]` - Sequence of glyphs for the cluster. May be empty for clusters whose
- `components: &'a [crate::text::cluster::SourceRange]` - If the cluster is a ligature, this contains the source range
- `data: crate::text::cluster::UserData` - Arbitrary user data-- taken from the initial character of the cluster.

**Methods:**

- `fn is_empty(self: &Self) -> bool` - Returns true if the cluster is empty. Empty clusters still represent
- `fn is_simple(self: &Self) -> bool` - Returns true if the cluster contains a single glyph. Note that a simple
- `fn is_ligature(self: &Self) -> bool` - Returns true if the cluster corresponds to multiple source clusters.
- `fn is_complex(self: &Self) -> bool` - Returns true if the cluster is complex-- that is if it contains more
- `fn advance(self: &Self) -> f32` - Computes the full advance width or height of the cluster.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::shape::cluster::GlyphInfo

*Struct*

Information for a glyph.

**Tuple Struct**: `(u16)`

**Methods:**

- `fn is_mark(self: Self) -> bool` - Returns true if the glyph is an attached mark.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



