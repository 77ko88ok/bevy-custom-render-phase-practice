**icu_collections > codepointtrie > error**

# Module: codepointtrie::error

## Contents

**Enums**

- [`Error`](#error) - A custom error type for [`CodePointTrie`](super::CodePointTrie).

---

## icu_collections::codepointtrie::error::Error

*Enum*

A custom error type for [`CodePointTrie`](super::CodePointTrie).

**Variants:**
- `FromDeserialized{ reason: &'static str }` - Could not construct [`CodePointTrie`](super::CodePointTrie) from deserialized values
- `EmptyDataVector` - [`CodePointTrie`](super::CodePointTrie) must be constructed from data vector with at least one element
- `IndexTooShortForFastAccess` - [`CodePointTrie`](super::CodePointTrie) must be constructed from index vector long enough to accommodate fast-path access
- `DataTooShortForFastAccess` - [`CodePointTrie`](super::CodePointTrie) must be constructed from data vector long enough to accommodate fast-path access
- `InvalidNullValue` - The null value is not a valid `T`

**Traits:** Error, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



