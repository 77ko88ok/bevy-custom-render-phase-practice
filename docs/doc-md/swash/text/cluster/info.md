**swash > text > cluster > info**

# Module: text::cluster::info

## Contents

**Structs**

- [`CharInfo`](#charinfo) - Information about a character including unicode properties and boundary
- [`ClusterInfo`](#clusterinfo) - Information about a cluster including content properties and boundary analysis.

**Enums**

- [`Emoji`](#emoji) - Presentation mode for an emoji cluster.
- [`Whitespace`](#whitespace) - Whitespace content of a cluster.

---

## swash::text::cluster::info::CharInfo

*Struct*

Information about a character including unicode properties and boundary
analysis.

**Tuple Struct**: `()`

**Methods:**

- `fn new(properties: Properties, boundary: Boundary) -> Self` - Creates new character information from Unicode properties and
- `fn properties(self: Self) -> Properties` - Returns the unicode properties for the character.
- `fn boundary(self: Self) -> Boundary` - Returns the boundary state.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(c: char) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(p: &Properties) -> Self`
- **From**
  - `fn from(p: Properties) -> Self`



## swash::text::cluster::info::ClusterInfo

*Struct*

Information about a cluster including content properties and boundary analysis.

**Tuple Struct**: `(u16)`

**Methods:**

- `fn is_broken(self: Self) -> bool` - Returns true if the cluster is missing an appropriate base
- `fn is_emoji(self: Self) -> bool` - Returns true if the cluster is an emoji.
- `fn emoji(self: Self) -> Emoji` - Returns the emoji presentation mode of the cluster.
- `fn is_whitespace(self: Self) -> bool` - Returns true if the cluster is whitespace.
- `fn whitespace(self: Self) -> Whitespace` - Returns the whitespace content of the cluster.
- `fn is_boundary(self: Self) -> bool` - Returns true if the cluster is a boundary.
- `fn boundary(self: Self) -> Boundary` - Returns the boundary state of the cluster.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> core::fmt::Result`



## swash::text::cluster::info::Emoji

*Enum*

Presentation mode for an emoji cluster.

**Variants:**
- `None` - Not an emoji.
- `Default` - Emoji with default presentation.
- `Text` - Emoji with text presentation.
- `Color` - Emoji with color presentation.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## swash::text::cluster::info::Whitespace

*Enum*

Whitespace content of a cluster.

**Variants:**
- `None` - Not a space.
- `Space` - Standard space.
- `NoBreakSpace` - Non-breaking space (U+00A0).
- `Tab` - Horizontal tab.
- `Newline` - Newline (CR, LF, or CRLF).
- `Other` - Other space.

**Methods:**

- `fn is_space_or_nbsp(self: Self) -> bool` - Returns true for space or no break space.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



