**rodio > conversions > sample**

# Module: conversions::sample

## Contents

**Structs**

- [`SampleTypeConverter`](#sampletypeconverter) - Converts the samples data type to `O`.

---

## rodio::conversions::sample::SampleTypeConverter

*Struct*

Converts the samples data type to `O`.

**Generic Parameters:**
- I
- O

**Methods:**

- `fn new(input: I) -> SampleTypeConverter<I, O>` - Builds a new converter.
- `fn into_inner(self: Self) -> I` - Destroys this iterator and returns the underlying iterator.
- `fn inner_mut(self: & mut Self) -> & mut I` - get mutable access to the iterator

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



