**rodio > conversions > channels**

# Module: conversions::channels

## Contents

**Structs**

- [`ChannelCountConverter`](#channelcountconverter) - Iterator that converts from a certain channel count to another.

---

## rodio::conversions::channels::ChannelCountConverter

*Struct*

Iterator that converts from a certain channel count to another.

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I, from: ChannelCount, to: ChannelCount) -> ChannelCountConverter<I>` - Initializes the iterator.
- `fn into_inner(self: Self) -> I` - Destroys this iterator and returns the underlying iterator.
- `fn inner_mut(self: & mut Self) -> & mut I` - Get mutable access to the iterator

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



