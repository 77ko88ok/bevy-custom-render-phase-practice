**swash > text > cluster**

# Module: text::cluster

## Contents

**Enums**

- [`Boundary`](#boundary) - Boundary type of a character or cluster.

**Type Aliases**

- [`UserData`](#userdata) - Arbitrary user data that can be associated with a character throughout

---

## swash::text::cluster::Boundary

*Enum*

Boundary type of a character or cluster.

**Variants:**
- `None` - Not a boundary.
- `Word` - Start of a word.
- `Line` - Potential line break.
- `Mandatory` - Mandatory line break.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## swash::text::cluster::UserData

*Type Alias*: `u32`

Arbitrary user data that can be associated with a character throughout
the shaping pipeline.



