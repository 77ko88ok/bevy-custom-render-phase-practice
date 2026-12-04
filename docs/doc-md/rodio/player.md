**rodio > player**

# Module: player

## Contents

**Structs**

- [`Player`](#player) - Handle to a device that outputs sounds.

---

## rodio::player::Player

*Struct*

Handle to a device that outputs sounds.

Dropping the `Player` stops all its sounds. You can use `detach` if you want the sounds to continue
playing.

**Methods:**

- `fn connect_new(mixer: &Mixer) -> Player` - Builds a new `Player`, beginning playback on a stream.
- `fn new() -> (Player, queue::SourcesQueueOutput)` - Builds a new `Player`.
- `fn append<S>(self: &Self, source: S)` - Appends a sound to the queue of sounds to play.
- `fn volume(self: &Self) -> Float` - Gets the volume of the sound.
- `fn set_volume(self: &Self, value: Float)` - Changes the volume of the sound.
- `fn speed(self: &Self) -> f32` - Gets the speed of the sound.
- `fn set_speed(self: &Self, value: f32)` - Changes the play speed of the sound. Does not adjust the samples, only the playback speed.
- `fn play(self: &Self)` - Resumes playback of a paused player.
- `fn try_seek(self: &Self, pos: Duration) -> Result<(), SeekError>` - Attempts to seek to a given position in the current source.
- `fn pause(self: &Self)` - Pauses playback of this player.
- `fn is_paused(self: &Self) -> bool` - Gets if a sink is paused
- `fn clear(self: &Self)` - Removes all currently loaded `Source`s from the `Player`, and pauses it.
- `fn skip_one(self: &Self)` - Skips to the next `Source` in the `Player`
- `fn stop(self: &Self)` - Stops the sink by emptying the queue.
- `fn detach(self: Self)` - Destroys the sink without stopping the sounds that are still playing.
- `fn sleep_until_end(self: &Self)` - Sleeps the current thread until the sound ends.
- `fn empty(self: &Self) -> bool` - Returns true if this sink has no more sounds to play.
- `fn len(self: &Self) -> usize` - Returns the number of sounds currently in the queue.
- `fn get_pos(self: &Self) -> Duration` - Returns the position of the sound that's being played.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



