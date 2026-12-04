**naga > proc > keyword_set**

# Module: proc::keyword_set

## Contents

**Structs**

- [`CaseInsensitiveKeywordSet`](#caseinsensitivekeywordset) - A case-insensitive, ASCII-only set of strings,
- [`KeywordSet`](#keywordset) - A case-sensitive set of strings,

---

## naga::proc::keyword_set::CaseInsensitiveKeywordSet

*Struct*

A case-insensitive, ASCII-only set of strings,
for use with [`Namer`][crate::proc::Namer] to avoid collisions with keywords and other reserved
identifiers.

This is currently implemented as a hash table.
Future versions of Naga may change the implementation based on speed and code size
considerations.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Returns a new mutable empty set.
- `fn empty() -> &'static Self` - Returns a reference to the empty set.
- `fn contains(self: &Self, identifier: &str) -> bool` - Returns whether the set contains the given string, with comparison

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Default**
  - `fn default() -> Self`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`



## naga::proc::keyword_set::KeywordSet

*Struct*

A case-sensitive set of strings,
for use with [`Namer`][crate::proc::Namer] to avoid collisions with keywords and other reserved
identifiers.

This is currently implemented as a hash table.
Future versions of Naga may change the implementation based on speed and code size
considerations.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Returns a new mutable empty set.
- `fn empty() -> &'static Self` - Returns a reference to the empty set.
- `fn contains(self: &Self, identifier: &str) -> bool` - Returns whether the set contains the given string.

**Traits:** Eq

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Default**
  - `fn default() -> Self`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



