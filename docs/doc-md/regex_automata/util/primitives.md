**regex_automata > util > primitives**

# Module: util::primitives

## Contents

**Structs**

- [`NonMaxUsize`](#nonmaxusize) - A `usize` that can never be `usize::MAX`.
- [`PatternID`](#patternid) - The identifier of a regex pattern, represented by a [`SmallIndex`].
- [`PatternIDError`](#patterniderror) - This error occurs when a value could not be constructed.
- [`SmallIndex`](#smallindex) - A type that represents a "small" index.
- [`SmallIndexError`](#smallindexerror) - This error occurs when a small index could not be constructed.
- [`StateID`](#stateid) - The identifier of a finite automaton state, represented by a
- [`StateIDError`](#stateiderror) - This error occurs when a value could not be constructed.

---

## regex_automata::util::primitives::NonMaxUsize

*Struct*

A `usize` that can never be `usize::MAX`.

This is similar to `core::num::NonZeroUsize`, but instead of not permitting
a zero value, this does not permit a max value.

This is useful in certain contexts where one wants to optimize the memory
usage of things that contain match offsets. Namely, since Rust slices
are guaranteed to never have a length exceeding `isize::MAX`, we can use
`usize::MAX` as a sentinel to indicate that no match was found. Indeed,
types like `Option<NonMaxUsize>` have exactly the same size in memory as a
`usize`.

This type is defined to be `repr(transparent)` for
`core::num::NonZeroUsize`, which is in turn defined to be
`repr(transparent)` for `usize`.

**Tuple Struct**: `()`

**Methods:**

- `fn new(value: usize) -> Option<NonMaxUsize>` - Create a new `NonMaxUsize` from the given value.
- `fn get(self: Self) -> usize` - Return the underlying `usize` value. The returned value is guaranteed

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::util::primitives::PatternID

*Struct*

The identifier of a regex pattern, represented by a [`SmallIndex`].

The identifier for a pattern corresponds to its relative position among
other patterns in a single finite state machine. Namely, when building
a multi-pattern regex engine, one must supply a sequence of patterns to
match. The position (starting at 0) of each pattern in that sequence
represents its identifier. This identifier is in turn used to identify and
report matches of that pattern in various APIs.

See the [`SmallIndex`] type for more information about what it means for
a pattern ID to be a "small index."

Note that this type is defined in the
[`util::primitives`](crate::util::primitives) module, but it is also
re-exported at the crate root due to how common it is.

**Tuple Struct**: `()`

**Methods:**

- `fn new(value: usize) -> Result<PatternID, PatternIDError>` - Create a new value that is represented by a "small index."
- `fn new_unchecked(value: usize) -> PatternID` - Create a new value without checking whether the given argument
- `fn must(value: usize) -> PatternID` - Like `new`, but panics if the given value is not valid.
- `fn as_usize(self: &Self) -> usize` - Return the internal value as a `usize`. This is guaranteed to
- `fn as_u64(self: &Self) -> u64` - Return the internal value as a `u64`. This is guaranteed to
- `fn as_u32(self: &Self) -> u32` - Return the internal value as a `u32`. This is guaranteed to
- `fn as_i32(self: &Self) -> i32` - Return the internal value as a i32`. This is guaranteed to
- `fn one_more(self: &Self) -> usize` - Returns one more than this value as a usize.
- `fn from_ne_bytes(bytes: [u8; 4]) -> Result<PatternID, PatternIDError>` - Decode this value from the bytes given using the native endian
- `fn from_ne_bytes_unchecked(bytes: [u8; 4]) -> PatternID` - Decode this value from the bytes given using the native endian
- `fn to_ne_bytes(self: &Self) -> [u8; 4]` - Return the underlying integer as raw bytes in native endian

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: u8) -> PatternID`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TryFrom**
  - `fn try_from(value: u16) -> Result<PatternID, PatternIDError>`
- **Default**
  - `fn default() -> Self`
- **TryFrom**
  - `fn try_from(value: u32) -> Result<PatternID, PatternIDError>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(value: u64) -> Result<PatternID, PatternIDError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(value: usize) -> Result<PatternID, PatternIDError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## regex_automata::util::primitives::PatternIDError

*Struct*

This error occurs when a value could not be constructed.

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_automata::util::primitives::SmallIndex

*Struct*

A type that represents a "small" index.

The main idea of this type is to provide something that can index memory,
but uses less memory than `usize` on 64-bit systems. Specifically, its
representation is always a `u32` and has `repr(transparent)` enabled. (So
it is safe to transmute between a `u32` and a `SmallIndex`.)

A small index is typically useful in cases where there is no practical way
that the index will overflow a 32-bit integer. A good example of this is
an NFA state. If you could somehow build an NFA with `2^30` states, its
memory usage would be exorbitant and its runtime execution would be so
slow as to be completely worthless. Therefore, this crate generally deems
it acceptable to return an error if it would otherwise build an NFA that
requires a slice longer than what a 32-bit integer can index. In exchange,
we can use 32-bit indices instead of 64-bit indices in various places.

This type ensures this by providing a constructor that will return an error
if its argument cannot fit into the type. This makes it much easier to
handle these sorts of boundary cases that are otherwise extremely subtle.

On all targets, this type guarantees that its value will fit in a `u32`,
`i32`, `usize` and an `isize`. This means that on 16-bit targets, for
example, this type's maximum value will never overflow an `isize`,
which means it will never overflow a `i16` even though its internal
representation is still a `u32`.

The purpose for making the type fit into even signed integer types like
`isize` is to guarantee that the difference between any two small indices
is itself also a small index. This is useful in certain contexts, e.g.,
for delta encoding.

# Other types

The following types wrap `SmallIndex` to provide a more focused use case:

* [`PatternID`] is for representing the identifiers of patterns.
* [`StateID`] is for representing the identifiers of states in finite
automata. It is used for both NFAs and DFAs.

# Representation

This type is always represented internally by a `u32` and is marked as
`repr(transparent)`. Thus, this type always has the same representation as
a `u32`. It is thus safe to transmute between a `u32` and a `SmallIndex`.

# Indexing

For convenience, callers may use a `SmallIndex` to index slices.

# Safety

While a `SmallIndex` is meant to guarantee that its value fits into `usize`
without using as much space as a `usize` on all targets, callers must
not rely on this property for safety. Callers may choose to rely on this
property for correctness however. For example, creating a `SmallIndex` with
an invalid value can be done in entirely safe code. This may in turn result
in panics or silent logical errors.

**Tuple Struct**: `()`

**Methods:**

- `fn new(index: usize) -> Result<SmallIndex, SmallIndexError>` - Create a new small index.
- `fn new_unchecked(index: usize) -> SmallIndex` - Create a new small index without checking whether the given value
- `fn must(index: usize) -> SmallIndex` - Like [`SmallIndex::new`], but panics if the given index is not valid.
- `fn as_usize(self: &Self) -> usize` - Return this small index as a `usize`. This is guaranteed to never
- `fn as_u64(self: &Self) -> u64` - Return this small index as a `u64`. This is guaranteed to never
- `fn as_u32(self: &Self) -> u32` - Return the internal `u32` of this small index. This is guaranteed to
- `fn as_i32(self: &Self) -> i32` - Return the internal `u32` of this small index represented as an `i32`.
- `fn one_more(self: &Self) -> usize` - Returns one more than this small index as a usize.
- `fn from_ne_bytes(bytes: [u8; 4]) -> Result<SmallIndex, SmallIndexError>` - Decode this small index from the bytes given using the native endian
- `fn from_ne_bytes_unchecked(bytes: [u8; 4]) -> SmallIndex` - Decode this small index from the bytes given using the native endian
- `fn to_ne_bytes(self: &Self) -> [u8; 4]` - Return the underlying small index integer as raw bytes in native endian

**Traits:** Eq, Copy

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(index: usize) -> Result<SmallIndex, SmallIndexError>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(index: u8) -> SmallIndex`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TryFrom**
  - `fn try_from(index: u16) -> Result<SmallIndex, SmallIndexError>`
- **Default**
  - `fn default() -> Self`
- **TryFrom**
  - `fn try_from(index: u32) -> Result<SmallIndex, SmallIndexError>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(index: u64) -> Result<SmallIndex, SmallIndexError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_automata::util::primitives::SmallIndexError

*Struct*

This error occurs when a small index could not be constructed.

This occurs when given an integer exceeding the maximum small index value.

When the `std` feature is enabled, this implements the `Error` trait.

**Methods:**

- `fn attempted(self: &Self) -> u64` - Returns the value that could not be converted to a small index.

**Traits:** Eq, Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::util::primitives::StateID

*Struct*

The identifier of a finite automaton state, represented by a
[`SmallIndex`].

Most regex engines in this crate are built on top of finite automata. Each
state in a finite automaton defines transitions from its state to another.
Those transitions point to other states via their identifiers, i.e., a
`StateID`. Since finite automata tend to contain many transitions, it is
much more memory efficient to define state IDs as small indices.

See the [`SmallIndex`] type for more information about what it means for
a state ID to be a "small index."

**Tuple Struct**: `()`

**Methods:**

- `fn new(value: usize) -> Result<StateID, StateIDError>` - Create a new value that is represented by a "small index."
- `fn new_unchecked(value: usize) -> StateID` - Create a new value without checking whether the given argument
- `fn must(value: usize) -> StateID` - Like `new`, but panics if the given value is not valid.
- `fn as_usize(self: &Self) -> usize` - Return the internal value as a `usize`. This is guaranteed to
- `fn as_u64(self: &Self) -> u64` - Return the internal value as a `u64`. This is guaranteed to
- `fn as_u32(self: &Self) -> u32` - Return the internal value as a `u32`. This is guaranteed to
- `fn as_i32(self: &Self) -> i32` - Return the internal value as a i32`. This is guaranteed to
- `fn one_more(self: &Self) -> usize` - Returns one more than this value as a usize.
- `fn from_ne_bytes(bytes: [u8; 4]) -> Result<StateID, StateIDError>` - Decode this value from the bytes given using the native endian
- `fn from_ne_bytes_unchecked(bytes: [u8; 4]) -> StateID` - Decode this value from the bytes given using the native endian
- `fn to_ne_bytes(self: &Self) -> [u8; 4]` - Return the underlying integer as raw bytes in native endian

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: u8) -> StateID`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **TryFrom**
  - `fn try_from(value: u64) -> Result<StateID, StateIDError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TryFrom**
  - `fn try_from(value: usize) -> Result<StateID, StateIDError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## regex_automata::util::primitives::StateIDError

*Struct*

This error occurs when a value could not be constructed.

This occurs when given an integer exceeding the maximum allowed
value.

When the `std` feature is enabled, this implements the `Error`
trait.

**Tuple Struct**: `()`

**Methods:**

- `fn attempted(self: &Self) -> u64` - Returns the value that could not be converted to an ID.

**Traits:** Eq, Error

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



