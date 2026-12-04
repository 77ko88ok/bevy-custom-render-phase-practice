**icu_normalizer**

# Module: icu_normalizer

## Contents

**Modules**

- [`properties`](#properties) - Access to the Unicode properties or property-based operations that
- [`provider`](#provider) - 🚧 \[Unstable\] Data provider struct definitions for this ICU4X component.
- [`uts46`](#uts46) - Bundles the part of UTS 46 that makes sense to implement as a

**Structs**

- [`ComposingNormalizer`](#composingnormalizer) - A normalizer for performing composing normalization.
- [`ComposingNormalizerBorrowed`](#composingnormalizerborrowed) - Borrowed version of a normalizer for performing composing normalization.
- [`Composition`](#composition) - An iterator adaptor that turns an `Iterator` over `char` into
- [`DecomposingNormalizer`](#decomposingnormalizer) - A normalizer for performing decomposing normalization.
- [`DecomposingNormalizerBorrowed`](#decomposingnormalizerborrowed) - Borrowed version of a normalizer for performing decomposing normalization.
- [`Decomposition`](#decomposition) - An iterator adaptor that turns an `Iterator` over `char` into

---

## icu_normalizer::ComposingNormalizer

*Struct*

A normalizer for performing composing normalization.

**Methods:**

- `fn as_borrowed(self: &Self) -> ComposingNormalizerBorrowed` - Constructs a borrowed version of this type for more efficient querying.
- `fn new_nfc() -> ComposingNormalizerBorrowed<'static>` - NFC constructor using compiled data.
- `fn try_new_nfc_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new_nfc`] that uses custom data provided by a [`DataProvider`].
- `fn new_nfkc() -> ComposingNormalizerBorrowed<'static>` - NFKC constructor using compiled data.
- `fn try_new_nfkc_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new_nfkc`] that uses custom data provided by a [`DataProvider`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::ComposingNormalizerBorrowed

*Struct*

Borrowed version of a normalizer for performing composing normalization.

**Generic Parameters:**
- 'a

**Methods:**

- `fn normalize_iter<I>(self: &Self, iter: I) -> Composition<'data, I>` - Wraps a delegate iterator into a composing iterator
- `fn normalize<'a>(self: &Self, text: &'a str) -> Cow<'a, str>` - Normalize a string slice into a `Cow<'a, str>`.
- `fn split_normalized<'a>(self: &Self, text: &'a str) -> (&'a str, &'a str)` - Split a string slice into maximum normalized prefix and unnormalized suffix
- `fn is_normalized(self: &Self, text: &str) -> bool` - Check whether a string slice is normalized.
- `fn normalize_to<W>(self: &Self, text: &str, sink: & mut W) -> core::fmt::Result` - Normalize a string slice into a `Write` sink.
- `fn static_to_owned(self: Self) -> ComposingNormalizer` - Cheaply converts a [`ComposingNormalizerBorrowed<'static>`] into a [`ComposingNormalizer`].
- `fn new_nfc() -> Self` - NFC constructor using compiled data.
- `fn new_nfkc() -> Self` - NFKC constructor using compiled data.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::Composition

*Struct*

An iterator adaptor that turns an `Iterator` over `char` into
a lazily-decomposed and then canonically composed `char` sequence.

**Generic Parameters:**
- 'data
- I

**Methods:**

- `fn compose(self: &Self, starter: char, second: char) -> Option<char>` - Performs canonical composition (including Hangul) on a pair of

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<char>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::DecomposingNormalizer

*Struct*

A normalizer for performing decomposing normalization.

**Methods:**

- `fn as_borrowed(self: &Self) -> DecomposingNormalizerBorrowed` - Constructs a borrowed version of this type for more efficient querying.
- `fn new_nfd() -> DecomposingNormalizerBorrowed<'static>` - NFD constructor using compiled data.
- `fn try_new_nfd_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new_nfd`] that uses custom data provided by a [`DataProvider`].
- `fn new_nfkd() -> DecomposingNormalizerBorrowed<'static>` - NFKD constructor using compiled data.
- `fn try_new_nfkd_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new_nfkd`] that uses custom data provided by a [`DataProvider`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::DecomposingNormalizerBorrowed

*Struct*

Borrowed version of a normalizer for performing decomposing normalization.

**Generic Parameters:**
- 'a

**Methods:**

- `fn normalize_iter<I>(self: &Self, iter: I) -> Decomposition<'data, I>` - Wraps a delegate iterator into a decomposing iterator
- `fn normalize<'a>(self: &Self, text: &'a str) -> Cow<'a, str>` - Normalize a string slice into a `Cow<'a, str>`.
- `fn split_normalized<'a>(self: &Self, text: &'a str) -> (&'a str, &'a str)` - Split a string slice into maximum normalized prefix and unnormalized suffix
- `fn is_normalized(self: &Self, text: &str) -> bool` - Check whether a string slice is normalized.
- `fn normalize_to<W>(self: &Self, text: &str, sink: & mut W) -> core::fmt::Result` - Normalize a string slice into a `Write` sink.
- `fn static_to_owned(self: Self) -> DecomposingNormalizer` - Cheaply converts a [`DecomposingNormalizerBorrowed<'static>`] into a [`DecomposingNormalizer`].
- `fn new_nfd() -> Self` - NFD constructor using compiled data.
- `fn new_nfkd() -> Self` - NFKD constructor using compiled data.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_normalizer::Decomposition

*Struct*

An iterator adaptor that turns an `Iterator` over `char` into
a lazily-decomposed `char` sequence.

**Generic Parameters:**
- 'data
- I

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<char>`



## Module: properties

Access to the Unicode properties or property-based operations that
are required for NFC and NFD.

Applications should generally use the full normalizers that are
provided at the top level of this crate. However, the APIs in this
module are provided for callers such as HarfBuzz that specifically
want access to the raw canonical composition operation e.g. for use in a
glyph-availability-guided custom normalizer.



## Module: provider

🚧 \[Unstable\] Data provider struct definitions for this ICU4X component.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

Read more about data providers: [`icu_provider`]



## Module: uts46

Bundles the part of UTS 46 that makes sense to implement as a
normalization.

This is meant to be used as a building block of an UTS 46
implementation, such as the `idna` crate.



