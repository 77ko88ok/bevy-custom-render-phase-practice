**zerotrie > error**

# Module: error

## Contents

**Enums**

- [`ZeroTrieBuildError`](#zerotriebuilderror) - Error types for the `zerotrie` crate.

---

## zerotrie::error::ZeroTrieBuildError

*Enum*

Error types for the `zerotrie` crate.

**Variants:**
- `NonAsciiError` - Non-ASCII data was added to an ASCII-only trie.
- `CapacityExceeded` - The trie reached its maximum supported capacity.
- `CouldNotSolvePerfectHash` - The builder could not solve the perfect hash function.
- `MixedCase` - Mixed-case data was added to a case-insensitive trie.
- `IllegalDelimiter` - Strings were added to a trie containing the delimiter.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



