**rodio > source > channel_volume**

# Module: source::channel_volume

## Contents

**Structs**

- [`ChannelVolume`](#channelvolume) - Combines channels in input into a single mono source, then plays that mono sound

---

## rodio::source::channel_volume::ChannelVolume

*Struct*

Combines channels in input into a single mono source, then plays that mono sound
to each channel at the volume given for that channel.

**Generic Parameters:**
- I

**Methods:**

- `fn new(input: I, channel_volumes: Vec<Float>) -> ChannelVolume<I>` - Wrap the input source and make it mono. Play that mono sound to each
- `fn set_volume(self: & mut Self, channel: usize, volume: Float)` - Sets the volume for a given channel number. Will panic if channel number
- `fn inner(self: &Self) -> &I` - Returns a reference to the inner source.
- `fn inner_mut(self: & mut Self) -> & mut I` - Returns a mutable reference to the inner source.
- `fn into_inner(self: Self) -> I` - Returns the inner source.

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



