**aho_corasick > util > primitives**

# Module: util::primitives

## Contents

**Structs**

- [`PatternID`](#patternid) - The identifier of a pattern in an Aho-Corasick automaton.
- [`PatternIDError`](#patterniderror) - This error occurs when an ID could not be constructed.
- [`StateID`](#stateid) - The identifier of a finite automaton state.
- [`StateIDError`](#stateiderror) - This error occurs when an ID could not be constructed.

---

## aho_corasick::util::primitives::PatternID

*Struct*

The identifier of a pattern in an Aho-Corasick automaton.

It is represented by a `u32` even on 64-bit systems in order to conserve
space. Namely, on all targets, this type guarantees that its value will
fit in a `u32`, `i32`, `usize` and an `isize`. This means that on 16-bit
targets, for example, this type's maximum value will never overflow an
`isize`, which means it will never overflow a `i16` even though its
internal representation is still a `u32`.

# Safety

While a `PatternID` is meant to guarantee that its value fits into `usize`
without using as much space as a `usize` on all targets, callers must
not rely on this property for safety. Callers may choose to rely on this
property for correctness however. For example, creating a `StateID` with an
invalid value can be done in entirely safe code. This may in turn result in
panics or silent logical errors.

**Tuple Struct**: `()`

**Methods:**

- `fn new(value: usize) -> Result<PatternID, PatternIDError>` - Create a new value that is represented by a "small index."
- `fn new_unchecked(value: usize) -> PatternID` - Create a new value without checking whether the given argument
- `fn from_u32_unchecked(index: u32) -> PatternID` - Create a new value from a `u32` without checking whether the
- `fn must(value: usize) -> PatternID` - Like `new`, but panics if the given value is not valid.
- `fn as_usize(self: &Self) -> usize` - Return the internal value as a `usize`. This is guaranteed to
- `fn as_u64(self: &Self) -> u64` - Return the internal value as a `u64`. This is guaranteed to
- `fn as_u32(self: &Self) -> u32` - Return the internal value as a `u32`. This is guaranteed to
- `fn as_i32(self: &Self) -> i32` - Return the internal value as a `i32`. This is guaranteed to
- `fn one_more(self: &Self) -> usize` - Returns one more than this value as a usize.
- `fn from_ne_bytes(bytes: [u8; 4]) -> Result<PatternID, PatternIDError>` - Decode this value from the bytes given using the native endian
- `fn from_ne_bytes_unchecked(bytes: [u8; 4]) -> PatternID` - Decode this value from the bytes given using the native endian
- `fn to_ne_bytes(self: &Self) -> [u8; 4]` - Return the underlying integer as raw bytes in native endian

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **TryFrom**
  - `fn try_from(value: u64) -> Result<PatternID, PatternIDError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(value: usize) -> Result<PatternID, PatternIDError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: u8) -> PatternID`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TryFrom**
  - `fn try_from(value: u16) -> Result<PatternID, PatternIDError>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<PatternID, PatternIDError>`



## aho_corasick::util::primitives::PatternIDError

*Struct*

This error occurs when an ID could not be constructed.

This occurs when given an integer exceeding the maximum allowed
value.

When the `std` feature is enabled, this implements the `Error`
trait.

**Tuple Struct**: `()`

**Methods:**

- `fn attempted(self: &Self) -> u64` - Returns the value that could not be converted to an ID.

**Traits:** Error, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## aho_corasick::util::primitives::StateID

*Struct*

The identifier of a finite automaton state.

It is represented by a `u32` even on 64-bit systems in order to conserve
space. Namely, on all targets, this type guarantees that its value will
fit in a `u32`, `i32`, `usize` and an `isize`. This means that on 16-bit
targets, for example, this type's maximum value will never overflow an
`isize`, which means it will never overflow a `i16` even though its
internal representation is still a `u32`.

# Safety

While a `StateID` is meant to guarantee that its value fits into `usize`
without using as much space as a `usize` on all targets, callers must
not rely on this property for safety. Callers may choose to rely on this
property for correctness however. For example, creating a `StateID` with an
invalid value can be done in entirely safe code. This may in turn result in
panics or silent logical errors.

**Tuple Struct**: `()`

**Methods:**

- `fn new(value: usize) -> Result<StateID, StateIDError>` - Create a new value that is represented by a "small index."
- `fn new_unchecked(value: usize) -> StateID` - Create a new value without checking whether the given argument
- `fn from_u32_unchecked(index: u32) -> StateID` - Create a new value from a `u32` without checking whether the
- `fn must(value: usize) -> StateID` - Like `new`, but panics if the given value is not valid.
- `fn as_usize(self: &Self) -> usize` - Return the internal value as a `usize`. This is guaranteed to
- `fn as_u64(self: &Self) -> u64` - Return the internal value as a `u64`. This is guaranteed to
- `fn as_u32(self: &Self) -> u32` - Return the internal value as a `u32`. This is guaranteed to
- `fn as_i32(self: &Self) -> i32` - Return the internal value as a `i32`. This is guaranteed to
- `fn one_more(self: &Self) -> usize` - Returns one more than this value as a usize.
- `fn from_ne_bytes(bytes: [u8; 4]) -> Result<StateID, StateIDError>` - Decode this value from the bytes given using the native endian
- `fn from_ne_bytes_unchecked(bytes: [u8; 4]) -> StateID` - Decode this value from the bytes given using the native endian
- `fn to_ne_bytes(self: &Self) -> [u8; 4]` - Return the underlying integer as raw bytes in native endian

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **TryFrom**
  - `fn try_from(value: u64) -> Result<StateID, StateIDError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(value: usize) -> Result<StateID, StateIDError>`
- **From**
  - `fn from(value: u8) -> StateID`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TryFrom**
  - `fn try_from(value: u16) -> Result<StateID, StateIDError>`
- **Default**
  - `fn default() -> Self`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<StateID, StateIDError>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## aho_corasick::util::primitives::StateIDError

*Struct*

This error occurs when an ID could not be constructed.

This occurs when given an integer exceeding the maximum allowed
value.

When the `std` feature is enabled, this implements the `Error`
trait.

**Tuple Struct**: `()`

**Methods:**

- `fn attempted(self: &Self) -> u64` - Returns the value that could not be converted to an ID.

**Traits:** Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



