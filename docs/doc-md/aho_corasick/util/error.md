**aho_corasick > util > error**

# Module: util::error

## Contents

**Structs**

- [`BuildError`](#builderror) - An error that occurred during the construction of an Aho-Corasick
- [`MatchError`](#matcherror) - An error that occurred during an Aho-Corasick search.

**Enums**

- [`MatchErrorKind`](#matcherrorkind) - The underlying kind of a [`MatchError`].

---

## aho_corasick::util::error::BuildError

*Struct*

An error that occurred during the construction of an Aho-Corasick
automaton.

Build errors occur when some kind of limit has been exceeded, either in the
number of states, the number of patterns of the length of a pattern. These
limits aren't part of the public API, but they should generally be large
enough to handle most use cases.

When the `std` feature is enabled, this implements the `std::error::Error`
trait.

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::util::error::MatchError

*Struct*

An error that occurred during an Aho-Corasick search.

An error that occurs during a search is limited to some kind of
misconfiguration that resulted in an illegal call. Stated differently,
whether an error occurs is not dependent on the specific bytes in the
haystack.

Examples of misconfiguration:

* Executing a stream or overlapping search on a searcher that was built was
something other than [`MatchKind::Standard`](crate::MatchKind::Standard)
semantics.
* Requested an anchored or an unanchored search on a searcher that doesn't
support unanchored or anchored searches, respectively.

When the `std` feature is enabled, this implements the `std::error::Error`
trait.

**Tuple Struct**: `()`

**Methods:**

- `fn new(kind: MatchErrorKind) -> MatchError` - Create a new error value with the given kind.
- `fn kind(self: &Self) -> &MatchErrorKind` - Returns a reference to the underlying error kind.
- `fn invalid_input_anchored() -> MatchError` - Create a new "invalid anchored search" error. This occurs when the
- `fn invalid_input_unanchored() -> MatchError` - Create a new "invalid unanchored search" error. This occurs when the
- `fn unsupported_stream(got: MatchKind) -> MatchError` - Create a new "unsupported stream search" error. This occurs when the
- `fn unsupported_overlapping(got: MatchKind) -> MatchError` - Create a new "unsupported overlapping search" error. This occurs when
- `fn unsupported_empty() -> MatchError` - Create a new "unsupported empty pattern" error. This occurs when the

**Traits:** Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## aho_corasick::util::error::MatchErrorKind

*Enum*

The underlying kind of a [`MatchError`].

This is a **non-exhaustive** enum. That means new variants may be added in
a semver-compatible release.

**Variants:**
- `InvalidInputAnchored` - An error indicating that an anchored search was requested, but from a
- `InvalidInputUnanchored` - An error indicating that an unanchored search was requested, but from a
- `UnsupportedStream{ got: crate::util::search::MatchKind }` - An error indicating that a stream search was attempted on an
- `UnsupportedOverlapping{ got: crate::util::search::MatchKind }` - An error indicating that an overlapping search was attempted on an
- `UnsupportedEmpty` - An error indicating that the operation requested doesn't support

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



