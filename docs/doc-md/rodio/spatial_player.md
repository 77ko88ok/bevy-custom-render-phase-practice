**rodio > spatial_player**

# Module: spatial_player

## Contents

**Structs**

- [`SpatialPlayer`](#spatialplayer) - A sink that allows changing the position of the source and the listeners

---

## rodio::spatial_player::SpatialPlayer

*Struct*

A sink that allows changing the position of the source and the listeners
ears while playing. The sources played are then transformed to give a simple
spatial effect. See [`Spatial`] for details.

**Methods:**

- `fn connect_new(mixer: &Mixer, emitter_position: [f32; 3], left_ear: [f32; 3], right_ear: [f32; 3]) -> SpatialPlayer` - Builds a new `SpatialPlayer`.
- `fn set_emitter_position(self: &Self, pos: [f32; 3])` - Sets the position of the sound emitter in 3 dimensional space.
- `fn set_left_ear_position(self: &Self, pos: [f32; 3])` - Sets the position of the left ear in 3 dimensional space.
- `fn set_right_ear_position(self: &Self, pos: [f32; 3])` - Sets the position of the right ear in 3 dimensional space.
- `fn append<S>(self: &Self, source: S)` - Appends a sound to the queue of sounds to play.
- `fn volume(self: &Self) -> Float`
- `fn set_volume(self: &Self, value: Float)` - Changes the volume of the sound.
- `fn speed(self: &Self) -> f32` - Changes the play speed of the sound. Does not adjust the samples, only the playback speed.
- `fn set_speed(self: &Self, value: f32)` - Changes the speed of the sound.
- `fn play(self: &Self)` - Resumes playback of a paused sound.
- `fn pause(self: &Self)` - Pauses playback of this player.
- `fn is_paused(self: &Self) -> bool` - Gets if a sound is paused
- `fn clear(self: &Self)` - Removes all currently loaded `Source`s from the `SpatialPlayer` and pauses it.
- `fn stop(self: &Self)` - Stops the sink by emptying the queue.
- `fn detach(self: Self)` - Destroys the sink without stopping the sounds that are still playing.
- `fn sleep_until_end(self: &Self)` - Sleeps the current thread until the sound ends.
- `fn empty(self: &Self) -> bool` - Returns true if this sink has no more sounds to play.
- `fn len(self: &Self) -> usize` - Returns the number of sounds currently in the queue.
- `fn try_seek(self: &Self, pos: Duration) -> Result<(), SeekError>` - Attempts to seek to a given position in the current source.
- `fn get_pos(self: &Self) -> Duration` - Returns the position of the sound that's being played.



