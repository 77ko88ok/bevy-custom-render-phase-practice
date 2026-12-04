**rodio > source > empty**

# Module: source::empty

## Contents

**Structs**

- [`Empty`](#empty) - An empty source.

---

## rodio::source::empty::Empty

*Struct*

An empty source.

**Unit Struct**

**Methods:**

- `fn new() -> Self` - An empty source that immediately ends without ever returning a sample to

**Traits:** Copy, ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, _: Duration) -> Result<(), SeekError>`



