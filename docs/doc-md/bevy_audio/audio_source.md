**bevy_audio > audio_source**

# Module: audio_source

## Contents

**Structs**

- [`AudioLoader`](#audioloader) - Loads files as [`AudioSource`] [`Assets`](bevy_asset::Assets)
- [`AudioSource`](#audiosource) - A source of audio data

**Traits**

- [`AddAudioSource`](#addaudiosource) - A trait that allows adding a custom audio source to the object.
- [`Decodable`](#decodable) - A type implementing this trait can be converted to a [`rodio::Source`] type.

---

## bevy_audio::audio_source::AddAudioSource

*Trait*

A trait that allows adding a custom audio source to the object.
This is implemented for [`App`][bevy_app::App] to allow registering custom [`Decodable`] types.

**Methods:**

- `add_audio_source`: Registers an audio source.



## bevy_audio::audio_source::AudioLoader

*Struct*

Loads files as [`AudioSource`] [`Assets`](bevy_asset::Assets)

This asset loader supports different audio formats based on the enable Bevy features.
The feature `bevy/vorbis` enables loading from `.ogg` files and is enabled by default.
Other file extensions can be loaded from with additional features:
`.mp3` with `bevy/mp3`
`.flac` with `bevy/flac` or `bevy/symphonia-flac`
`.wav` with `bevy/wav` or `bevy/symphonia-wav`
The `bevy/audio-all-formats` feature collection will enable all supported audio formats.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **AssetLoader**
  - `fn load(self: &Self, reader: & mut dyn Reader, _settings: &<Self as >::Settings, _load_context: & mut LoadContext) -> Result<AudioSource, <Self as >::Error>`
  - `fn extensions(self: &Self) -> &[&str]`



## bevy_audio::audio_source::AudioSource

*Struct*

A source of audio data

**Fields:**
- `bytes: alloc::sync::Arc<[u8]>` - Raw data of the audio source.

**Traits:** Asset

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Decodable**
  - `fn decoder(self: &Self) -> <Self as >::Decoder`



## bevy_audio::audio_source::Decodable

*Trait*

A type implementing this trait can be converted to a [`rodio::Source`] type.

It must be [`Send`] and [`Sync`] in order to be registered.
Types that implement this trait usually contain raw sound data that can be converted into an iterator of samples.
This trait is implemented for [`AudioSource`].
Check the example [`decodable`](https://github.com/bevyengine/bevy/blob/latest/examples/audio/decodable.rs) for how to implement this trait on a custom type.

**Methods:**

- `Decoder`: The type of the iterator of the audio samples,
- `decoder`: Build and return a [`Self::Decoder`] of the implementing type



