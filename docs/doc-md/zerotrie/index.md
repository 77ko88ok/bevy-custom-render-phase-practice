# zerotrie

A data structure offering zero-copy storage and retrieval of byte strings, with a focus
on the efficient storage of ASCII strings. Strings are mapped to `usize` values.

[`ZeroTrie`] does not support mutation because doing so would require recomputing the entire
data structure. Instead, it supports conversion to and from [`LiteMap`] and [`BTreeMap`].

There are multiple variants of [`ZeroTrie`] optimized for different use cases.

# Safe Rust

All runtime lookup code in this crate is 100% safe Rust.

A small amount of unsafe Rust is used in these situations:

- Constructing unsized transparent newtypes (i.e. <https://github.com/rust-lang/rust/issues/18806>),
  which is reachable from builder code and when creating a `&TypedZeroTrie<[u8]>` DST.
- Implementing unsafe traits when the `zerovec` feature is enabled

# Examples

```
use zerotrie::ZeroTrie;

let data: &[(&str, usize)] = &[("abc", 11), ("xyz", 22), ("axyb", 33)];

let trie: ZeroTrie<Vec<u8>> = data.iter().copied().collect();

assert_eq!(trie.get("axyb"), Some(33));
assert_eq!(trie.byte_len(), 18);
```

# Internal Structure

To read about the internal structure of [`ZeroTrie`], build the docs with private modules:

```bash
cargo doc --document-private-items --all-features --no-deps --open
```

[`LiteMap`]: litemap::LiteMap
[`BTreeMap`]: alloc::collections::BTreeMap

## Modules

### [`zerotrie`](zerotrie.md)

*1 module*

### [`byte_phf`](byte_phf.md)

*1 struct, 2 functions*

### [`byte_phf::PerfectByteHashMap`](byte_phf/PerfectByteHashMap.md)

*3 functions*

### [`cursor`](cursor.md)

*3 structs*

### [`cursor::ZeroAsciiIgnoreCaseTrieCursor`](cursor/ZeroAsciiIgnoreCaseTrieCursor.md)

*1 function*

### [`cursor::ZeroTrieSimpleAsciiCursor`](cursor/ZeroTrieSimpleAsciiCursor.md)

*4 functions*

### [`error`](error.md)

*1 enum*

### [`reader`](reader.md)

*1 struct*

### [`zerotrie`](zerotrie.md)

*5 structs*

### [`zerotrie::ZeroAsciiIgnoreCaseTrie`](zerotrie/ZeroAsciiIgnoreCaseTrie.md)

*1 function*

### [`zerotrie::ZeroTrieSimpleAscii`](zerotrie/ZeroTrieSimpleAscii.md)

*3 functions*

