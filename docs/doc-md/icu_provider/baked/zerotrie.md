**icu_provider > baked > zerotrie**

# Module: baked::zerotrie

## Contents

**Structs**

- [`Data`](#data) - Regular baked data: a trie for lookups and a slice of values
- [`DataForVarULEs`](#dataforvarules) - Optimized data stored as a single [`VarZeroSlice`] to reduce token count
- [`DataRef`](#dataref) - Regular baked data: a trie for lookups and a slice of values

**Constants**

- [`ID_SEPARATOR`](#id_separator) - This is a valid separator as `DataLocale` will never produce it.

---

## icu_provider::baked::zerotrie::Data

*Struct*

Regular baked data: a trie for lookups and a slice of values

**Generic Parameters:**
- M

**Methods:**

- `fn from_trie_and_values_unchecked(trie: ZeroTrieSimpleAscii<&'static [u8]>, values: &'static [<M as >::DataStruct]) -> Self` - Construct from a trie and values

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DataStore**
  - `fn get(self: &Self, id: DataIdentifierBorrowed, attributes_prefix_match: bool) -> Option<DataPayload<M>>`
  - `fn iter(self: &'static Self) -> <Self as >::IterReturn`



## icu_provider::baked::zerotrie::DataForVarULEs

*Struct*

Optimized data stored as a single [`VarZeroSlice`] to reduce token count

**Generic Parameters:**
- M

**Methods:**

- `fn from_trie_and_values_unchecked(trie: ZeroTrieSimpleAscii<&'static [u8]>, values: &'static VarZeroSlice<<<M as >::DataStruct as MaybeAsVarULE>::EncodedStruct, Index32>) -> Self` - Construct from a trie and values

**Trait Implementations:**

- **DataStore**
  - `fn get(self: &Self, id: DataIdentifierBorrowed, attributes_prefix_match: bool) -> Option<DataPayload<M>>`
  - `fn iter(self: &'static Self) -> <Self as >::IterReturn`



## icu_provider::baked::zerotrie::DataRef

*Struct*

Regular baked data: a trie for lookups and a slice of values

**Generic Parameters:**
- M

**Methods:**

- `fn from_trie_and_refs_unchecked(trie: ZeroTrieSimpleAscii<&'static [u8]>, values: &'static [&'static <M as >::DataStruct]) -> Self` - Construct from a trie and references to values

**Trait Implementations:**

- **DataStore**
  - `fn get(self: &Self, id: DataIdentifierBorrowed, attributes_prefix_match: bool) -> Option<DataPayload<M>>`
  - `fn iter(self: &'static Self) -> <Self as >::IterReturn`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::baked::zerotrie::ID_SEPARATOR

*Constant*: `u8`

This is a valid separator as `DataLocale` will never produce it.

Mostly for internal use



