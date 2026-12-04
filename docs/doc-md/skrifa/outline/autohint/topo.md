**skrifa > outline > autohint > topo**

# Module: outline::autohint::topo

## Contents

**Structs**

- [`Axis`](#axis) - Segments and edges for one dimension of an outline.
- [`BlueProvenance`](#blueprovenance) - Source for an alignment zone.
- [`Edge`](#edge) - Sequence of segments used for grid-fitting.
- [`Segment`](#segment) - Sequence of points with a single dominant direction.
- [`TopoFlags`](#topoflags) - Flags that define the properties of segments and edges.

**Enums**

- [`Dimension`](#dimension) - The dimension of an axis.

---

## skrifa::outline::autohint::topo::Axis

*Struct*

Segments and edges for one dimension of an outline.


**Methods:**

- `fn dimension(self: &Self) -> Dimension` - Returns the dimension of the axis.
- `fn major_direction(self: &Self) -> Direction` - Returns the dominant direction, depending on dimension and the
- `fn segments(self: &Self) -> &[Segment]` - Returns the collection of computed segments.
- `fn edges(self: &Self) -> &[Edge]` - Returns the collection of computed edges.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## skrifa::outline::autohint::topo::BlueProvenance

*Struct*

Source for an alignment zone.

**Fields:**
- `index: u16` - Index of the blue in the associated metrics.
- `is_shoot: bool` - Was the blue an overshoot?

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::autohint::topo::Dimension

*Enum*

The dimension of an axis.

**Variants:**
- `Horizontal` - Metrics and geometry in the horizontal direction.
- `Vertical` - Metrics and geometry in the vertical direction.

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



## skrifa::outline::autohint::topo::Edge

*Struct*

Sequence of segments used for grid-fitting.


**Methods:**

- `fn original_position(self: &Self) -> i16` - Returns the original unscaled position in font units.
- `fn scaled_position(self: &Self) -> i32` - Returns the original scaled position.
- `fn position(self: &Self) -> i32` - Returns the hinted position.
- `fn flags(self: &Self) -> TopoFlags` - Returns flags that define the properties of the edge.
- `fn direction(self: &Self) -> Direction` - Returns the dominant direction of the edge.
- `fn blue_edge(self: &Self) -> Option<ScaledWidth>` - Returns the width of the captured blue zone.
- `fn blue_provenance(self: &Self) -> Option<BlueProvenance>` - Returns which blue zone was selected and whether the overshoot
- `fn link_index(self: &Self) -> Option<u16>` - Returns the index of the linked edge.
- `fn serif_index(self: &Self) -> Option<u16>` - Returns the index of the associated serif edge.
- `fn scale(self: &Self) -> i32` - Returns the computed scale factor of the edge.
- `fn segment_indices(self: &Self) -> (u16, u16)` - Returns the indices of the first and last segments that define the

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::autohint::topo::Segment

*Struct*

Sequence of points with a single dominant direction.


**Methods:**

- `fn flags(self: &Self) -> TopoFlags` - Returns flags describing the properties of the segment.
- `fn direction(self: &Self) -> Direction` - Returns the dominant direction of the segment.
- `fn position(self: &Self) -> i16` - Returns the computed position of the segment.
- `fn delta(self: &Self) -> i16` - Returns the deviation from the computed position.
- `fn min_coord(self: &Self) -> i16` - Returns the minimum coordinate of the segment.
- `fn max_coord(self: &Self) -> i16` - Returns the maximum coordinate of the segment.
- `fn height(self: &Self) -> i16` - Returns the hinted height of the segment.
- `fn score(self: &Self) -> i32` - Returns the computed score of the segment; used during stem matching.
- `fn length(self: &Self) -> i32` - Returns the computed length of the segment; used during stem matching.
- `fn link_index(self: &Self) -> Option<u16>` - Returns the index of the best candidate for a stem link.
- `fn serif_index(self: &Self) -> Option<u16>` - Returns the index of the best candidate for a serif link.
- `fn point_indices(self: &Self) -> (u16, u16)` - Returns the indices of first and last points that define the segment.
- `fn edge_index(self: &Self) -> Option<u16>` - Returns the index of edge that is associated with the segment.
- `fn next_in_edge_index(self: &Self) -> Option<u16>` - Returns the index of next segment in the associated edge's segment

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::outline::autohint::topo::TopoFlags

*Struct*

Flags that define the properties of segments and edges.


**Tuple Struct**: `()`

**Methods:**

- `fn from_bits_truncate(bits: u8) -> Self` - Creates new flags, truncating the given bits to valid values.
- `fn to_bits(self: Self) -> u8` - Returns the underlying flag bits.
- `fn contains(self: Self, other: Self) -> bool` - Returns true if `self` contains all flags in `other`.
- `fn intersects(self: Self, other: Self) -> bool` - Returns true if `self` contains any flags in `other`.

**Traits:** Copy, Eq

**Trait Implementations:**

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
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> <Self as >::Output`
- **Default**
  - `fn default() -> Self`



