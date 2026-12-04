**aho_corasick > packed > api**

# Module: packed::api

## Contents

**Structs**

- [`Builder`](#builder) - A builder for constructing a packed searcher from a collection of patterns.
- [`Config`](#config) - The configuration for a packed multiple pattern searcher.
- [`FindIter`](#finditer) - An iterator over non-overlapping matches from a packed searcher.
- [`Searcher`](#searcher) - A packed searcher for quickly finding occurrences of multiple patterns.

**Enums**

- [`MatchKind`](#matchkind) - A knob for controlling the match semantics of a packed multiple string

---

## aho_corasick::packed::api::Builder

*Struct*

A builder for constructing a packed searcher from a collection of patterns.

# Example

This example shows how to use a builder to construct a searcher. By
default, leftmost-first match semantics are used.

```
use aho_corasick::{packed::{Builder, MatchKind}, PatternID};

# fn example() -> Option<()> {
let searcher = Builder::new()
    .add("foobar")
    .add("foo")
    .build()?;
let matches: Vec<PatternID> = searcher
    .find_iter("foobar")
    .map(|mat| mat.pattern())
    .collect();
assert_eq!(vec![PatternID::ZERO], matches);
# Some(()) }
# if cfg!(all(feature = "std", any(
#     target_arch = "x86_64", target_arch = "aarch64",
# ))) {
#     example().unwrap()
# } else {
#     assert!(example().is_none());
# }
```

**Methods:**

- `fn new() -> Builder` - Create a new builder for constructing a multi-pattern searcher. This
- `fn build(self: &Self) -> Option<Searcher>` - Build a searcher from the patterns added to this builder so far.
- `fn add<P>(self: & mut Self, pattern: P) -> & mut Builder` - Add the given pattern to this set to match.
- `fn extend<I, P>(self: & mut Self, patterns: I) -> & mut Builder` - Add the given iterator of patterns to this set to match.
- `fn len(self: &Self) -> usize` - Returns the number of patterns added to this builder.
- `fn minimum_len(self: &Self) -> usize` - Returns the length, in bytes, of the shortest pattern added.

**Trait Implementations:**

- **Default**
  - `fn default() -> Builder`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::packed::api::Config

*Struct*

The configuration for a packed multiple pattern searcher.

The configuration is currently limited only to being able to select the
match semantics (leftmost-first or leftmost-longest) of a searcher. In the
future, more knobs may be made available.

A configuration produces a [`packed::Builder`](Builder), which in turn can
be used to construct a [`packed::Searcher`](Searcher) for searching.

# Example

This example shows how to use leftmost-longest semantics instead of the
default (leftmost-first).

```
use aho_corasick::{packed::{Config, MatchKind}, PatternID};

# fn example() -> Option<()> {
let searcher = Config::new()
    .match_kind(MatchKind::LeftmostLongest)
    .builder()
    .add("foo")
    .add("foobar")
    .build()?;
let matches: Vec<PatternID> = searcher
    .find_iter("foobar")
    .map(|mat| mat.pattern())
    .collect();
assert_eq!(vec![PatternID::must(1)], matches);
# Some(()) }
# if cfg!(all(feature = "std", any(
#     target_arch = "x86_64", target_arch = "aarch64",
# ))) {
#     example().unwrap()
# } else {
#     assert!(example().is_none());
# }
```

**Methods:**

- `fn new() -> Config` - Create a new default configuration. A default configuration uses
- `fn builder(self: &Self) -> Builder` - Create a packed builder from this configuration. The builder can be
- `fn match_kind(self: & mut Self, kind: MatchKind) -> & mut Config` - Set the match semantics for this configuration.
- `fn heuristic_pattern_limits(self: & mut Self, yes: bool) -> & mut Config` - Request that heuristic limitations on the number of patterns be

**Trait Implementations:**

- **Default**
  - `fn default() -> Config`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## aho_corasick::packed::api::FindIter

*Struct*

An iterator over non-overlapping matches from a packed searcher.

The lifetime `'s` refers to the lifetime of the underlying [`Searcher`],
while the lifetime `'h` refers to the lifetime of the haystack being
searched.

**Generic Parameters:**
- 's
- 'h

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Match>`



## aho_corasick::packed::api::MatchKind

*Enum*

A knob for controlling the match semantics of a packed multiple string
searcher.

This differs from the [`MatchKind`](crate::MatchKind) type in the top-level
crate module in that it doesn't support "standard" match semantics,
and instead only supports leftmost-first or leftmost-longest. Namely,
"standard" semantics cannot be easily supported by packed searchers.

For more information on the distinction between leftmost-first and
leftmost-longest, see the docs on the top-level `MatchKind` type.

Unlike the top-level `MatchKind` type, the default match semantics for this
type are leftmost-first.

**Variants:**
- `LeftmostFirst` - Use leftmost-first match semantics, which reports leftmost matches.
- `LeftmostLongest` - Use leftmost-longest match semantics, which reports leftmost matches.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> MatchKind`



## aho_corasick::packed::api::Searcher

*Struct*

A packed searcher for quickly finding occurrences of multiple patterns.

If callers need more flexible construction, or if one wants to change the
match semantics (either leftmost-first or leftmost-longest), then one can
use the [`Config`] and/or [`Builder`] types for more fine grained control.

# Example

This example shows how to create a searcher from an iterator of patterns.
By default, leftmost-first match semantics are used.

```
use aho_corasick::{packed::{MatchKind, Searcher}, PatternID};

# fn example() -> Option<()> {
let searcher = Searcher::new(["foobar", "foo"].iter().cloned())?;
let matches: Vec<PatternID> = searcher
    .find_iter("foobar")
    .map(|mat| mat.pattern())
    .collect();
assert_eq!(vec![PatternID::ZERO], matches);
# Some(()) }
# if cfg!(all(feature = "std", any(
#     target_arch = "x86_64", target_arch = "aarch64",
# ))) {
#     example().unwrap()
# } else {
#     assert!(example().is_none());
# }
```

**Methods:**

- `fn new<I, P>(patterns: I) -> Option<Searcher>` - A convenience function for constructing a searcher from an iterator
- `fn config() -> Config` - A convenience function for calling `Config::new()`.
- `fn builder() -> Builder` - A convenience function for calling `Builder::new()`.
- `fn find<B>(self: &Self, haystack: B) -> Option<Match>` - Return the first occurrence of any of the patterns in this searcher,
- `fn find_in<B>(self: &Self, haystack: B, span: Span) -> Option<Match>` - Return the first occurrence of any of the patterns in this searcher,
- `fn find_iter<'a, 'b, B>(self: &'a Self, haystack: &'b B) -> FindIter<'a, 'b>` - Return an iterator of non-overlapping occurrences of the patterns in
- `fn match_kind(self: &Self) -> &MatchKind` - Returns the match kind used by this packed searcher.
- `fn minimum_len(self: &Self) -> usize` - Returns the minimum length of a haystack that is required in order for
- `fn memory_usage(self: &Self) -> usize` - Returns the approximate total amount of heap used by this searcher, in

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



