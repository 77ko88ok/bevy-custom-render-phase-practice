**fontique > source**

# Module: source

## Contents

**Structs**

- [`SourceId`](#sourceid) - Unique identifier for a font source.
- [`SourceInfo`](#sourceinfo) - Handle that associates font data with a unique identifier.

**Enums**

- [`SourceKind`](#sourcekind) - Font data that is either a path to the font file or shared data in memory.

---

## fontique::source::SourceId

*Struct*

Unique identifier for a font source.

See [`SourceInfo`].

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new unique identifier.
- `fn to_u64(self: Self) -> u64` - Returns the underlying integer value.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fontique::source::SourceInfo

*Struct*

Handle that associates font data with a unique identifier.

**Fields:**
- `id: SourceId`
- `kind: SourceKind`

**Methods:**

- `fn new(id: SourceId, kind: SourceKind) -> Self` - Creates a new source with the given identifier and kind.
- `fn id(self: &Self) -> SourceId` - Returns the unique identifier for the source.
- `fn kind(self: &Self) -> &SourceKind` - Returns the kind of the source.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## fontique::source::SourceKind

*Enum*

Font data that is either a path to the font file or shared data in memory.

See [`SourceInfo`].

**Variants:**
- `Memory(linebender_resource_handle::Blob<u8>)` - Shared data containing the content of the font file.
- `Path(sync::Arc<path::Path>)` - Path to a font file.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



