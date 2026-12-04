**regex_automata > util > alphabet**

# Module: util::alphabet

## Contents

**Structs**

- [`ByteClassElements`](#byteclasselements) - An iterator over all elements in an equivalence class.
- [`ByteClassIter`](#byteclassiter) - An iterator over each equivalence class.
- [`ByteClassRepresentatives`](#byteclassrepresentatives) - An iterator over representative bytes from each equivalence class.
- [`ByteClasses`](#byteclasses) - A representation of byte oriented equivalence classes.
- [`Unit`](#unit) - Unit represents a single unit of haystack for DFA based regex engines.

---

## regex_automata::util::alphabet::ByteClassElements

*Struct*

An iterator over all elements in an equivalence class.

This is created by the [`ByteClasses::elements`] method.

The lifetime `'a` refers to the lifetime of the byte classes that this
iterator was created from.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Unit>`



## regex_automata::util::alphabet::ByteClassIter

*Struct*

An iterator over each equivalence class.

The last element in this iterator always corresponds to [`Unit::eoi`].

This is created by the [`ByteClasses::iter`] method.

The lifetime `'a` refers to the lifetime of the byte classes that this
iterator was created from.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Unit>`



## regex_automata::util::alphabet::ByteClassRepresentatives

*Struct*

An iterator over representative bytes from each equivalence class.

This is created by the [`ByteClasses::representatives`] method.

The lifetime `'a` refers to the lifetime of the byte classes that this
iterator was created from.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Unit>`



## regex_automata::util::alphabet::ByteClasses

*Struct*

A representation of byte oriented equivalence classes.

This is used in a DFA to reduce the size of the transition table. This can
have a particularly large impact not only on the total size of a dense DFA,
but also on compile times.

The essential idea here is that the alphabet of a DFA is shrunk from the
usual 256 distinct byte values down to a set of equivalence classes. The
guarantee you get is that any byte belonging to the same equivalence class
can be treated as if it were any other byte in the same class, and the
result of a search wouldn't change.

# Example

This example shows how to get byte classes from an
[`NFA`](crate::nfa::thompson::NFA) and ask for the class of various bytes.

```
use regex_automata::nfa::thompson::NFA;

let nfa = NFA::new("[a-z]+")?;
let classes = nfa.byte_classes();
// 'a' and 'z' are in the same class for this regex.
assert_eq!(classes.get(b'a'), classes.get(b'z'));
// But 'a' and 'A' are not.
assert_ne!(classes.get(b'a'), classes.get(b'A'));

# Ok::<(), Box<dyn std::error::Error>>(())
```

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> ByteClasses` - Creates a new set of equivalence classes where all bytes are mapped to
- `fn singletons() -> ByteClasses` - Creates a new set of equivalence classes where each byte belongs to
- `fn set(self: & mut Self, byte: u8, class: u8)` - Set the equivalence class for the given byte.
- `fn get(self: &Self, byte: u8) -> u8` - Get the equivalence class for the given byte.
- `fn get_by_unit(self: &Self, unit: Unit) -> usize` - Get the equivalence class for the given haystack unit and return the
- `fn eoi(self: &Self) -> Unit` - Create a unit that represents the "end of input" sentinel based on the
- `fn alphabet_len(self: &Self) -> usize` - Return the total number of elements in the alphabet represented by
- `fn stride2(self: &Self) -> usize` - Returns the stride, as a base-2 exponent, required for these
- `fn is_singleton(self: &Self) -> bool` - Returns true if and only if every byte in this class maps to its own
- `fn iter(self: &Self) -> ByteClassIter` - Returns an iterator over all equivalence classes in this set.
- `fn representatives<R>(self: &Self, range: R) -> ByteClassRepresentatives` - Returns an iterator over a sequence of representative bytes from each
- `fn elements(self: &Self, class: Unit) -> ByteClassElements` - Returns an iterator of the bytes in the given equivalence class.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> ByteClasses`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## regex_automata::util::alphabet::Unit

*Struct*

Unit represents a single unit of haystack for DFA based regex engines.

It is not expected for consumers of this crate to need to use this type
unless they are implementing their own DFA. And even then, it's not
required: implementors may use other techniques to handle haystack units.

Typically, a single unit of haystack for a DFA would be a single byte.
However, for the DFAs in this crate, matches are delayed by a single byte
in order to handle look-ahead assertions (`\b`, `$` and `\z`). Thus, once
we have consumed the haystack, we must run the DFA through one additional
transition using a unit that indicates the haystack has ended.

There is no way to represent a sentinel with a `u8` since all possible
values *may* be valid haystack units to a DFA, therefore this type
explicitly adds room for a sentinel value.

The sentinel EOI value is always its own equivalence class and is
ultimately represented by adding 1 to the maximum equivalence class value.
So for example, the regex `^[a-z]+$` might be split into the following
equivalence classes:

```text
0 => [\x00-`]
1 => [a-z]
2 => [{-\xFF]
3 => [EOI]
```

Where EOI is the special sentinel value that is always in its own
singleton equivalence class.

**Tuple Struct**: `()`

**Methods:**

- `fn u8(byte: u8) -> Unit` - Create a new haystack unit from a byte value.
- `fn eoi(num_byte_equiv_classes: usize) -> Unit` - Create a new "end of input" haystack unit.
- `fn as_u8(self: Self) -> Option<u8>` - If this unit is not an "end of input" sentinel, then returns its
- `fn as_eoi(self: Self) -> Option<u16>` - If this unit is an "end of input" sentinel, then return the underlying
- `fn as_usize(self: Self) -> usize` - Return this unit as a `usize`, regardless of whether it is a byte value
- `fn is_byte(self: Self, byte: u8) -> bool` - Returns true if and only of this unit is a byte value equivalent to the
- `fn is_eoi(self: Self) -> bool` - Returns true when this unit represents an "end of input" sentinel.
- `fn is_word_byte(self: Self) -> bool` - Returns true when this unit corresponds to an ASCII word byte.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



