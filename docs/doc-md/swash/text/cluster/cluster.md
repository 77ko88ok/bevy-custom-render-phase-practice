**swash > text > cluster > cluster**

# Module: text::cluster::cluster

## Contents

**Structs**

- [`CharCluster`](#charcluster) - Character cluster; output from the parser and input to the shaper.
- [`SourceRange`](#sourcerange) - Source range of a cluster in code units.

**Enums**

- [`Status`](#status) - Iterative status of mapping a character cluster to nominal glyph identifiers.

**Constants**

- [`MAX_CLUSTER_SIZE`](#max_cluster_size) - The maximum number of characters in a single cluster.

---

## swash::text::cluster::cluster::CharCluster

*Struct*

Character cluster; output from the parser and input to the shaper.

**Methods:**

- `fn new() -> Self` - Creates a new empty cluster.
- `fn info(self: &Self) -> ClusterInfo` - Returns the cluster information.
- `fn user_data(self: &Self) -> UserData` - Returns the primary user data for the cluster.
- `fn range(self: &Self) -> SourceRange` - Returns the source range for the cluster in code units.
- `fn is_empty(self: &Self) -> bool` - Returns true if the cluster is empty.
- `fn chars(self: &Self) -> &[Char]` - Returns the sequence of characters in the cluster.
- `fn mapped_chars(self: &Self) -> &[Char]` - Returns the currently mapped sequence of characters in the cluster.
- `fn map<impl Fn(char) -> GlyphId>(self: & mut Self, f: impl Trait) -> Status` - Applies a nominal glyph identifier mapping to the cluster, returning
- `fn clear(self: & mut Self)` - Resets the cluster to the initial empty state.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## swash::text::cluster::cluster::MAX_CLUSTER_SIZE

*Constant*: `usize`

The maximum number of characters in a single cluster.



## swash::text::cluster::cluster::SourceRange

*Struct*

Source range of a cluster in code units.

**Fields:**
- `start: u32`
- `end: u32`

**Methods:**

- `fn to_range(self: Self) -> Range<usize>` - Converts the source range into a `usize` range.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## swash::text::cluster::cluster::Status

*Enum*

Iterative status of mapping a character cluster to nominal glyph identifiers.

**Variants:**
- `Discard` - Mapping should be skipped.
- `Keep` - The best mapping so far.
- `Complete` - Complete mapping.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



