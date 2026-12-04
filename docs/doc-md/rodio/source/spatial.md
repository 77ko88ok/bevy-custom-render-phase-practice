**rodio > source > spatial**

# Module: source::spatial

## Contents

**Structs**

- [`Spatial`](#spatial) - A simple spatial audio source. The underlying source is transformed to Mono

---

## rodio::source::spatial::Spatial

*Struct*

A simple spatial audio source. The underlying source is transformed to Mono
and then played in stereo. The left and right channel's volume are amplified
differently depending on the distance of the left and right ear to the source.

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I, emitter_position: [f32; 3], left_ear: [f32; 3], right_ear: [f32; 3]) -> Spatial<I>` - Builds a new `SpatialPlayer`, beginning playback on a stream.
- `fn set_positions(self: & mut Self, emitter_pos: [f32; 3], left_ear: [f32; 3], right_ear: [f32; 3])` - Sets the position of the emitter and ears in the 3D world.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<I as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



