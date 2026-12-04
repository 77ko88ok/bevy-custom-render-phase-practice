**parley > layout > cluster**

# Module: layout::cluster

## Contents

**Structs**

- [`Cluster`](#cluster) - Atomic unit of text.
- [`ClusterPath`](#clusterpath) - Index based path to a cluster.

**Enums**

- [`Affinity`](#affinity) - Determines how a cursor attaches to a cluster.
- [`ClusterSide`](#clusterside) - Defines the visual side of the cluster for hit testing.

---

## parley::layout::cluster::Affinity

*Enum*

Determines how a cursor attaches to a cluster.

**Variants:**
- `Downstream` - Cursor is attached to the character that is logically following in the
- `Upstream` - Cursor is attached to the character that is logically preceding in the

**Methods:**

- `fn invert(self: &Self) -> Self`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::cluster::Cluster

*Struct*

Atomic unit of text.

**Generic Parameters:**
- 'a
- B

**Methods:**

- `fn from_byte_index(layout: &'a Layout<B>, byte_index: usize) -> Option<Self>` - Returns the cluster for the given layout and byte index.
- `fn from_point_exact(layout: &'a Layout<B>, x: f32, y: f32) -> Option<(Self, ClusterSide)>` - Returns the cluster and side which is at the specified position in the given layout. If no cluster is
- `fn from_point(layout: &'a Layout<B>, x: f32, y: f32) -> Option<(Self, ClusterSide)>` - Returns the cluster and side which is at the specified position in the given layout. If no cluster is
- `fn line(self: &Self) -> Line<'a, B>` - Returns the line that contains the cluster.
- `fn run(self: &Self) -> Run<'a, B>` - Returns the run that contains the cluster.
- `fn path(self: &Self) -> ClusterPath` - Returns the path that contains the set of indices to reach the cluster
- `fn text_range(self: &Self) -> Range<usize>` - Returns the range of text that defines the cluster.
- `fn first_style(self: &Self) -> &Style<B>` - Returns the first style that applies to the cluster. If the cluster contains multiple glyphs
- `fn advance(self: &Self) -> f32` - Returns the advance of the cluster.
- `fn is_rtl(self: &Self) -> bool` - Returns `true` if this is a right-to-left cluster.
- `fn is_ligature_start(self: &Self) -> bool` - Returns `true` if the cluster is the beginning of a ligature.
- `fn is_ligature_continuation(self: &Self) -> bool` - Returns `true` if the cluster is a ligature continuation.
- `fn is_word_boundary(self: &Self) -> bool` - Returns `true` if the cluster is a word boundary.
- `fn is_soft_line_break(self: &Self) -> bool` - Returns `true` if the cluster is a soft line break.
- `fn is_hard_line_break(self: &Self) -> bool` - Returns `true` if the cluster is a hard line break.
- `fn is_space_or_nbsp(self: &Self) -> bool` - Returns `true` if the cluster is a space or no-break space.
- `fn is_emoji(self: &Self) -> bool` - Returns `true` if the cluster is an emoji sequence.
- `fn glyphs(self: &Self) -> impl Trait` - Returns an iterator over the glyphs in the cluster.
- `fn is_start_of_line(self: &Self) -> bool` - Returns `true` if this cluster is at the beginning of a line.
- `fn is_end_of_line(self: &Self) -> bool` - Returns `true` if this cluster is at the end of a line.
- `fn is_line_break(self: &Self) -> Option<BreakReason>` - If the cluster as at the end of the line, returns the reason
- `fn next_logical(self: &Self) -> Option<Self>` - Returns the cluster that follows this one in logical order.
- `fn previous_logical(self: &Self) -> Option<Self>` - Returns the cluster that precedes this one in logical order.
- `fn next_visual(self: &Self) -> Option<Self>` - Returns the cluster that follows this one in visual order.
- `fn previous_visual(self: &Self) -> Option<Self>` - Returns the cluster that precedes this one in visual order.
- `fn next_logical_word(self: &Self) -> Option<Self>` - Returns the next cluster that is marked as a word boundary.
- `fn next_visual_word(self: &Self) -> Option<Self>` - Returns the next cluster that is marked as a word boundary.
- `fn previous_logical_word(self: &Self) -> Option<Self>` - Returns the previous cluster that is marked as a word boundary.
- `fn previous_visual_word(self: &Self) -> Option<Self>` - Returns the previous cluster that is marked as a word boundary.
- `fn visual_offset(self: &Self) -> Option<f32>` - Returns the visual offset of this cluster along direction of text flow.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::cluster::ClusterPath

*Struct*

Index based path to a cluster.

**Methods:**

- `fn line_index(self: &Self) -> usize` - Returns the index of the line containing this cluster.
- `fn run_index(self: &Self) -> usize` - Returns the index of the run (within the owning line) containing this
- `fn logical_index(self: &Self) -> usize` - Returns the logical index of the cluster within the owning run.
- `fn line<'a, B>(self: &Self, layout: &'a Layout<B>) -> Option<Line<'a, B>>` - Returns the line for this path and the specified layout.
- `fn run<'a, B>(self: &Self, layout: &'a Layout<B>) -> Option<Run<'a, B>>` - Returns the run for this path and the specified layout.
- `fn cluster<'a, B>(self: &Self, layout: &'a Layout<B>) -> Option<Cluster<'a, B>>` - Returns the cluster for this path and the specified layout.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parley::layout::cluster::ClusterSide

*Enum*

Defines the visual side of the cluster for hit testing.

See [`Cluster::from_point`].

**Variants:**
- `Left` - Cluster was hit on the left half.
- `Right` - Cluster was hit on the right half.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



