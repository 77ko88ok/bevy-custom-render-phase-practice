**icu_segmenter > provider > complex > dictionary**

# Module: provider::complex::dictionary

## Contents

**Enums**

- [`DictionaryBreakData`](#dictionarybreakdata) - char16trie data for dictionary break

---

## icu_segmenter::provider::complex::dictionary::DictionaryBreakData

*Enum*

char16trie data for dictionary break

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Variants:**
- `Char16Trie(icu_collections::char16trie::Char16Trie<'data>)` - A dictionary encoded as a [`Char16Trie`]. Used for data where the majority
- `ZeroTrie{ alphabet: icu_collections::codepointinvlist::CodePointInversionList<'data>, trie: zerotrie::ZeroTrieSimpleAscii<zerovec::ZeroVec<'data, u8>> }` - A dictionary encoded as a [`ZeroTrieSimpleAscii`] and a sorted alphabet

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ZeroFrom**
  - `fn zero_from(this: &'zf DictionaryBreakData<'zf_inner>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



