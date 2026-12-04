**zerotrie > cursor**

# Module: cursor

## Contents

**Structs**

- [`AsciiProbeResult`](#asciiproberesult) - Information about a probed edge.
- [`ZeroAsciiIgnoreCaseTrieCursor`](#zeroasciiignorecasetriecursor) - A cursor into a [`ZeroAsciiIgnoreCaseTrie`], useful for stepwise lookup.
- [`ZeroTrieSimpleAsciiCursor`](#zerotriesimpleasciicursor) - A cursor into a [`ZeroTrieSimpleAscii`], useful for stepwise lookup.

---

## zerotrie::cursor::AsciiProbeResult

*Struct*

Information about a probed edge.

**Fields:**
- `byte: u8` - The character's byte value between this node and its parent.
- `total_siblings: u8` - The number of siblings of this node, _including itself_.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zerotrie::cursor::ZeroAsciiIgnoreCaseTrieCursor

*Struct*

A cursor into a [`ZeroAsciiIgnoreCaseTrie`], useful for stepwise lookup.

For examples, see [`ZeroAsciiIgnoreCaseTrie::cursor()`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn step(self: & mut Self, byte: u8) -> Option<u8>` - Steps the cursor one byte into the trie.
- `fn take_value(self: & mut Self) -> Option<usize>` - Takes the value at the current position.
- `fn probe(self: & mut Self, index: usize) -> Option<AsciiProbeResult>` - Probes the next byte in the cursor.
- `fn is_empty(self: &Self) -> bool` - Checks whether the cursor points to an empty trie.
- `fn into_suffix_trie(self: Self) -> ZeroAsciiIgnoreCaseTrie<&'a [u8]>` - Returns a trie for all suffixes that begin with the previously stepped

**Trait Implementations:**

- **Write**
  - `fn write_str(self: & mut Self, s: &str) -> fmt::Result` - Steps the cursor through each ASCII byte of the string.
  - `fn write_char(self: & mut Self, c: char) -> fmt::Result` - Equivalent to [`ZeroAsciiIgnoreCaseTrieCursor::step()`], except returns
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## zerotrie::cursor::ZeroTrieSimpleAsciiCursor

*Struct*

A cursor into a [`ZeroTrieSimpleAscii`], useful for stepwise lookup.

For examples, see [`ZeroTrieSimpleAscii::cursor()`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn step(self: & mut Self, byte: u8)` - Steps the cursor one character into the trie based on the character's byte value.
- `fn take_value(self: & mut Self) -> Option<usize>` - Takes the value at the current position.
- `fn probe(self: & mut Self, index: usize) -> Option<AsciiProbeResult>` - Steps the cursor one character into the trie based on an edge index,
- `fn is_empty(self: &Self) -> bool` - Checks whether the cursor points to an empty trie.
- `fn into_suffix_trie(self: Self) -> ZeroTrieSimpleAscii<&'a [u8]>` - Returns a trie for all suffixes that begin with the previously stepped

**Trait Implementations:**

- **Write**
  - `fn write_str(self: & mut Self, s: &str) -> fmt::Result` - Steps the cursor through each ASCII byte of the string.
  - `fn write_char(self: & mut Self, c: char) -> fmt::Result` - Equivalent to [`ZeroTrieSimpleAsciiCursor::step()`], except returns
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



