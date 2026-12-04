**rodio > source > empty_callback**

# Module: source::empty_callback

## Contents

**Structs**

- [`EmptyCallback`](#emptycallback) - An empty source that executes a callback function

---

## rodio::source::empty_callback::EmptyCallback

*Struct*

An empty source that executes a callback function

**Methods:**

- `fn new(callback: Box<dyn Send>) -> EmptyCallback` - Create an empty source that executes a callback function.

**Trait Implementations:**

- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, _: Duration) -> Result<(), SeekError>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



