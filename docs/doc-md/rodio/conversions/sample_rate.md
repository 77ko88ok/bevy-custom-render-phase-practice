**rodio > conversions > sample_rate**

# Module: conversions::sample_rate

## Contents

**Structs**

- [`SampleRateConverter`](#samplerateconverter) - Iterator that converts from a certain sample rate to another.

---

## rodio::conversions::sample_rate::SampleRateConverter

*Struct*

Iterator that converts from a certain sample rate to another.

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I, from: SampleRate, to: SampleRate, num_channels: ChannelCount) -> SampleRateConverter<I>` - Create new sample rate converter.
- `fn into_inner(self: Self) -> I` - Destroys this iterator and returns the underlying iterator.
- `fn inner_mut(self: & mut Self) -> & mut I` - Get mutable access to the iterator
- `fn inner(self: &Self) -> &I` - Get a reference to the underlying iterator

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



