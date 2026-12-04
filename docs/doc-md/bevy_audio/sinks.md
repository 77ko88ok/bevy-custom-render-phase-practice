**bevy_audio > sinks**

# Module: sinks

## Contents

**Structs**

- [`AudioSink`](#audiosink) - Used to control audio during playback.
- [`SpatialAudioSink`](#spatialaudiosink) - Used to control spatial audio during playback.

**Traits**

- [`AudioSinkPlayback`](#audiosinkplayback) - Common interactions with an audio sink.

---

## bevy_audio::sinks::AudioSink

*Struct*

Used to control audio during playback.

Bevy inserts this component onto your entities when it begins playing an audio source.
Use [`AudioPlayer`][crate::AudioPlayer] to trigger that to happen.

You can use this component to modify the playback settings while the audio is playing.

If this component is removed from an entity, and an [`AudioSource`][crate::AudioSource] is
attached to that entity, that [`AudioSource`][crate::AudioSource] will start playing. If
that source is unchanged, that translates to the audio restarting.

**Methods:**

- `fn new(sink: Player) -> Self` - Create a new audio sink.

**Trait Implementations:**

- **AudioSinkPlayback**
  - `fn volume(self: &Self) -> Volume`
  - `fn set_volume(self: & mut Self, volume: Volume)`
  - `fn speed(self: &Self) -> f32`
  - `fn set_speed(self: &Self, speed: f32)`
  - `fn play(self: &Self)`
  - `fn position(self: &Self) -> Duration`
  - `fn try_seek(self: &Self, pos: Duration) -> Result<(), SeekError>`
  - `fn pause(self: &Self)`
  - `fn is_paused(self: &Self) -> bool`
  - `fn stop(self: &Self)`
  - `fn empty(self: &Self) -> bool`
  - `fn is_muted(self: &Self) -> bool`
  - `fn mute(self: & mut Self)`
  - `fn unmute(self: & mut Self)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_audio::sinks::AudioSinkPlayback

*Trait*

Common interactions with an audio sink.

**Methods:**

- `volume`: Gets the volume of the sound as a [`Volume`].
- `set_volume`: Changes the volume of the sound to the given [`Volume`].
- `speed`: Gets the speed of the sound.
- `set_speed`: Changes the speed of the sound.
- `play`: Resumes playback of a paused sink.
- `position`: Returns the position of the sound that's being played.
- `try_seek`: Attempts to seek to a given position in the current source.
- `pause`: Pauses playback of this sink.
- `toggle_playback`: Toggles playback of the sink.
- `is_paused`: Returns true if the sink is paused.
- `stop`: Stops the sink.
- `empty`: Returns true if this sink has no more sounds to play.
- `is_muted`: Returns true if the sink is muted.
- `mute`: Mutes the sink.
- `unmute`: Unmutes the sink.
- `toggle_mute`: Toggles whether the sink is muted or not.



## bevy_audio::sinks::SpatialAudioSink

*Struct*

Used to control spatial audio during playback.

Bevy inserts this component onto your entities when it begins playing an audio source
that's configured to use spatial audio.

You can use this component to modify the playback settings while the audio is playing.

If this component is removed from an entity, and a [`AudioSource`][crate::AudioSource] is
attached to that entity, that [`AudioSource`][crate::AudioSource] will start playing. If
that source is unchanged, that translates to the audio restarting.

**Methods:**

- `fn set_ears_position(self: &Self, left_position: Vec3, right_position: Vec3)` - Set the two ears position.
- `fn set_listener_position(self: &Self, position: Transform, gap: f32)` - Set the listener position, with an ear on each side separated by `gap`.
- `fn set_emitter_position(self: &Self, position: Vec3)` - Set the emitter position.
- `fn new(sink: SpatialPlayer) -> Self` - Create a new spatial audio sink.

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **AudioSinkPlayback**
  - `fn volume(self: &Self) -> Volume`
  - `fn set_volume(self: & mut Self, volume: Volume)`
  - `fn speed(self: &Self) -> f32`
  - `fn set_speed(self: &Self, speed: f32)`
  - `fn play(self: &Self)`
  - `fn position(self: &Self) -> Duration`
  - `fn try_seek(self: &Self, pos: Duration) -> Result<(), SeekError>`
  - `fn pause(self: &Self)`
  - `fn is_paused(self: &Self) -> bool`
  - `fn stop(self: &Self)`
  - `fn empty(self: &Self) -> bool`
  - `fn is_muted(self: &Self) -> bool`
  - `fn mute(self: & mut Self)`
  - `fn unmute(self: & mut Self)`



