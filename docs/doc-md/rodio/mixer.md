**rodio > mixer**

# Module: mixer

## Contents

**Structs**

- [`Mixer`](#mixer) - The input of the mixer.
- [`MixerSource`](#mixersource) - The output of the mixer. Implements `Source`.

**Functions**

- [`mixer`](#mixer) - Builds a new mixer.

---

## rodio::mixer::Mixer

*Struct*

The input of the mixer.

**Tuple Struct**: `()`

**Methods:**

- `fn add<T>(self: &Self, source: T)` - Adds a new source to mix to the existing ones.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## rodio::mixer::MixerSource

*Struct*

The output of the mixer. Implements `Source`.

**Trait Implementations:**

- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, _: Duration) -> Result<(), SeekError>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## rodio::mixer::mixer

*Function*

Builds a new mixer.

You can choose the characteristics of the output thanks to this constructor. All the sounds
added to the mixer will be converted to these values.

After creating a mixer, you can add new sounds with the controller.

Note that mixer without any input source behaves like an `Empty` (not: `Zero`) source,
and thus, just after appending to a player, the mixer is removed from the player.
As a result, input sources added to the mixer later might not be forwarded to the player.
Add `Zero` source to prevent detaching the mixer from player.

```rust
fn mixer(channels: crate::common::ChannelCount, sample_rate: crate::common::SampleRate) -> (Mixer, MixerSource)
```



