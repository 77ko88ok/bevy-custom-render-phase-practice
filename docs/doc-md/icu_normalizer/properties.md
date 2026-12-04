**icu_normalizer > properties**

# Module: properties

## Contents

**Structs**

- [`CanonicalCombiningClassMap`](#canonicalcombiningclassmap) - Lookup of the `Canonical_Combining_Class` Unicode property.
- [`CanonicalCombiningClassMapBorrowed`](#canonicalcombiningclassmapborrowed) - Borrowed version of lookup of the `Canonical_Combining_Class` Unicode property.
- [`CanonicalComposition`](#canonicalcomposition) - The raw canonical composition operation.
- [`CanonicalCompositionBorrowed`](#canonicalcompositionborrowed) - Borrowed version of the raw canonical composition operation.
- [`CanonicalDecomposition`](#canonicaldecomposition) - The raw (non-recursive) canonical decomposition operation.
- [`CanonicalDecompositionBorrowed`](#canonicaldecompositionborrowed) - Borrowed version of the raw (non-recursive) canonical decomposition operation.

**Enums**

- [`Decomposed`](#decomposed) - The outcome of non-recursive canonical decomposition of a character.

---

## icu_normalizer::properties::CanonicalCombiningClassMap

*Struct*

Lookup of the `Canonical_Combining_Class` Unicode property.

**Methods:**

- `fn as_borrowed(self: &Self) -> CanonicalCombiningClassMapBorrowed` - Constructs a borrowed version of this type for more efficient querying.
- `fn new() -> CanonicalCombiningClassMapBorrowed<'static>` - Construct from compiled data.
- `fn try_new_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::properties::CanonicalCombiningClassMapBorrowed

*Struct*

Borrowed version of lookup of the `Canonical_Combining_Class` Unicode property.

# Example

```
use icu::properties::props::CanonicalCombiningClass;
use icu::normalizer::properties::CanonicalCombiningClassMapBorrowed;

let map = CanonicalCombiningClassMapBorrowed::new();
assert_eq!(map.get('a'), CanonicalCombiningClass::NotReordered); // U+0061: LATIN SMALL LETTER A
assert_eq!(map.get32(0x0301), CanonicalCombiningClass::Above); // U+0301: COMBINING ACUTE ACCENT
```

**Generic Parameters:**
- 'a

**Methods:**

- `fn get_u8(self: &Self, c: char) -> u8` - Look up the canonical combining class for a scalar value.
- `fn get32_u8(self: &Self, c: u32) -> u8` - Look up the canonical combining class for a scalar value
- `fn static_to_owned(self: Self) -> CanonicalCombiningClassMap` - Cheaply converts a [`CanonicalCombiningClassMapBorrowed<'static>`] into a [`CanonicalCombiningClassMap`].
- `fn new() -> Self` - Construct from compiled data.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::properties::CanonicalComposition

*Struct*

The raw canonical composition operation.

Callers should generally use `ComposingNormalizer` instead of this API.
However, this API is provided for callers such as HarfBuzz that specifically
want access to the raw canonical composition operation e.g. for use in a
glyph-availability-guided custom normalizer.

**Methods:**

- `fn as_borrowed(self: &Self) -> CanonicalCompositionBorrowed` - Constructs a borrowed version of this type for more efficient querying.
- `fn new() -> CanonicalCompositionBorrowed<'static>` - Constructs a new `CanonicalCompositionBorrowed` using compiled data.
- `fn try_new_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::properties::CanonicalCompositionBorrowed

*Struct*

Borrowed version of the raw canonical composition operation.

Callers should generally use `ComposingNormalizer` instead of this API.
However, this API is provided for callers such as HarfBuzz that specifically
want access to the raw canonical composition operation e.g. for use in a
glyph-availability-guided custom normalizer.

**Generic Parameters:**
- 'a

**Methods:**

- `fn compose(self: Self, starter: char, second: char) -> Option<char>` - Performs canonical composition (including Hangul) on a pair of
- `fn static_to_owned(self: Self) -> CanonicalComposition` - Cheaply converts a [`CanonicalCompositionBorrowed<'static>`] into a [`CanonicalComposition`].
- `fn new() -> Self` - Constructs a new `CanonicalComposition` using compiled data.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::properties::CanonicalDecomposition

*Struct*

The raw (non-recursive) canonical decomposition operation.

Callers should generally use `DecomposingNormalizer` instead of this API.
However, this API is provided for callers such as HarfBuzz that specifically
want access to non-recursive canonical decomposition e.g. for use in a
glyph-availability-guided custom normalizer.

**Methods:**

- `fn as_borrowed(self: &Self) -> CanonicalDecompositionBorrowed` - Constructs a borrowed version of this type for more efficient querying.
- `fn new() -> CanonicalDecompositionBorrowed<'static>` - Construct from compiled data.
- `fn try_new_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::properties::CanonicalDecompositionBorrowed

*Struct*

Borrowed version of the raw (non-recursive) canonical decomposition operation.

Callers should generally use `DecomposingNormalizer` instead of this API.
However, this API is provided for callers such as HarfBuzz that specifically
want access to non-recursive canonical decomposition e.g. for use in a
glyph-availability-guided custom normalizer.

**Generic Parameters:**
- 'a

**Methods:**

- `fn decompose(self: &Self, c: char) -> Decomposed` - Performs non-recursive canonical decomposition (including for Hangul).
- `fn static_to_owned(self: Self) -> CanonicalDecomposition` - Cheaply converts a [`CanonicalDecompositionBorrowed<'static>`] into a [`CanonicalDecomposition`].
- `fn new() -> Self` - Construct from compiled data.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::properties::Decomposed

*Enum*

The outcome of non-recursive canonical decomposition of a character.

**Variants:**
- `Default` - The character is its own canonical decomposition.
- `Singleton(char)` - The character decomposes to a single different character.
- `Expansion(char, char)` - The character decomposes to two characters.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



