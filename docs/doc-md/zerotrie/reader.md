**zerotrie > reader**

# Module: reader

## Contents

**Structs**

- [`ZeroTrieIterator`](#zerotrieiterator) - Iterator type for walking the byte sequences contained in a [`ZeroTrie`](crate::ZeroTrie).

---

## zerotrie::reader::ZeroTrieIterator

*Struct*

Iterator type for walking the byte sequences contained in a [`ZeroTrie`](crate::ZeroTrie).

✨ *Enabled with the `alloc` Cargo feature.*

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



