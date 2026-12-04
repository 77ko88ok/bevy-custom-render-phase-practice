**icu_collections > codepointtrie > planes**

# Module: codepointtrie::planes

## Contents

**Functions**

- [`get_planes_trie`](#get_planes_trie) - Return a [`CodePointTrie`] that returns the Unicode plane number, an

---

## icu_collections::codepointtrie::planes::get_planes_trie

*Function*

Return a [`CodePointTrie`] that returns the Unicode plane number, an
integer from 0-16 inclusive, for each code point.

This `CodePointTrie`
does not actually represent any Unicode property, but it is provided in
case it is useful to users of `CodePointTrie` for testing or other
purposes. See <https://www.unicode.org/glossary/#plane>.

```rust
fn get_planes_trie() -> CodePointTrie<'static, u8>
```



