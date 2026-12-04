**regex_automata > util > escape**

# Module: util::escape

## Contents

**Structs**

- [`DebugByte`](#debugbyte) - Provides a convenient `Debug` implementation for a `u8`.
- [`DebugHaystack`](#debughaystack) - Provides a convenient `Debug` implementation for `&[u8]`.

---

## regex_automata::util::escape::DebugByte

*Struct*

Provides a convenient `Debug` implementation for a `u8`.

The `Debug` impl treats the byte as an ASCII, and emits a human readable
representation of it. If the byte isn't ASCII, then it's emitted as a hex
escape sequence.

**Tuple Struct**: `(u8)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## regex_automata::util::escape::DebugHaystack

*Struct*

Provides a convenient `Debug` implementation for `&[u8]`.

This generally works best when the bytes are presumed to be mostly UTF-8,
but will work for anything. For any bytes that aren't UTF-8, they are
emitted as hex escape sequences.

**Generic Parameters:**
- 'a

**Tuple Struct**: `(&'a [u8])`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



