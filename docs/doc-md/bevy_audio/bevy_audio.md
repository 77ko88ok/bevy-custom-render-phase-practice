**bevy_audio**

# Module: bevy_audio

## Contents

**Modules**

- [`prelude`](#prelude) - The audio prelude.

**Structs**

- [`AudioPlugin`](#audioplugin) - Adds support for audio playback to a Bevy Application

---

## bevy_audio::AudioPlugin

*Struct*

Adds support for audio playback to a Bevy Application

Insert an [`AudioPlayer`] onto your entities to play audio.

**Fields:**
- `global_volume: GlobalVolume` - The global volume for all audio entities.
- `default_spatial_scale: SpatialScale` - The scale factor applied to the positions of audio sources and listeners for

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## Module: prelude

The audio prelude.

This includes the most common types in this crate, re-exported for your convenience.



