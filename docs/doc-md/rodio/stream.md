**rodio > stream**

# Module: stream

## Contents

**Structs**

- [`DeviceSinkBuilder`](#devicesinkbuilder) - Convenience builder for audio OS-player.
- [`DeviceSinkConfig`](#devicesinkconfig) - Describes the OS-Sink's configuration
- [`MixerDeviceSink`](#mixerdevicesink) - `cpal::Stream` container. Use `mixer()` method to control output.

**Enums**

- [`DeviceSinkError`](#devicesinkerror) - Errors that might occur when interfacing with audio output.
- [`PlayError`](#playerror) - An error occurred while attempting to play a sound.

**Functions**

- [`play`](#play) - A convenience function. Plays a sound once.
- [`supported_output_configs`](#supported_output_configs) - Return all formats supported by the device.

---

## rodio::stream::DeviceSinkBuilder

*Struct*

Convenience builder for audio OS-player.
It provides methods to configure several parameters of the audio output and opening default
device. See examples for use-cases.

<div class="warning">When the DeviceSink is dropped playback will end, and the associated
OS-Sink will be disposed</div>

**Generic Parameters:**
- E

**Methods:**

- `fn with_device(self: Self, device: cpal::Device) -> DeviceSinkBuilder<E>` - Sets output audio device keeping all existing stream parameters intact.
- `fn with_channels(self: Self, channel_count: ChannelCount) -> DeviceSinkBuilder<E>` - Sets number of OS-Sink's channels.
- `fn with_sample_rate(self: Self, sample_rate: SampleRate) -> DeviceSinkBuilder<E>` - Sets OS-Sink's sample rate.
- `fn with_buffer_size(self: Self, buffer_size: cpal::BufferSize) -> DeviceSinkBuilder<E>` - Sets preferred output buffer size.
- `fn with_sample_format(self: Self, sample_format: SampleFormat) -> DeviceSinkBuilder<E>` - Select scalar type that will carry a sample.
- `fn with_supported_config(self: Self, config: &cpal::SupportedStreamConfig) -> DeviceSinkBuilder<E>` - Set available parameters from a CPAL supported config. You can get a list of
- `fn with_config(self: Self, config: &cpal::StreamConfig) -> DeviceSinkBuilder<E>` - Set all OS-Sink parameters at once from CPAL stream config.
- `fn with_error_callback<F>(self: Self, callback: F) -> DeviceSinkBuilder<F>` - Set a callback that will be called when an error occurs with the stream
- `fn open_stream(self: Self) -> Result<MixerDeviceSink, DeviceSinkError>` - Open OS-Sink using parameters configured so far.
- `fn open_sink_or_fallback(self: &Self) -> Result<MixerDeviceSink, DeviceSinkError>` - Try opening a new OS-Sink with the builder's current stream configuration.
- `fn from_device(device: cpal::Device) -> Result<DeviceSinkBuilder, DeviceSinkError>` - Sets output device and its default parameters.
- `fn from_default_device() -> Result<DeviceSinkBuilder, DeviceSinkError>` - Sets default OS-Sink parameters for default output audio device.
- `fn open_default_sink() -> Result<MixerDeviceSink, DeviceSinkError>` - Try to open a new OS-Sink for the default output device with its default configuration.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## rodio::stream::DeviceSinkConfig

*Struct*

Describes the OS-Sink's configuration

**Methods:**

- `fn channel_count(self: &Self) -> ChannelCount` - Access the OS-Sink config's channel count.
- `fn sample_rate(self: &Self) -> SampleRate` - Access the OS-Sink config's sample rate.
- `fn buffer_size(self: &Self) -> &BufferSize` - Access the OS-Sink config's buffer size.
- `fn sample_format(self: &Self) -> SampleFormat` - Access the OS-Sink config's sample format.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rodio::stream::DeviceSinkError

*Enum*

Errors that might occur when interfacing with audio output.

**Variants:**
- `PlayError(cpal::PlayStreamError)` - Could not start playing the sink, see [cpal::PlayStreamError] for
- `DefaultSinkConfigError(cpal::DefaultStreamConfigError)` - Failed to get the stream config for the given device. See
- `BuildError(cpal::BuildStreamError)` - Error opening sink with OS. See [cpal::BuildStreamError] for details.
- `SupportedConfigsError(cpal::SupportedStreamConfigsError)` - Could not list supported configs for the device. Maybe it
- `NoDevice` - Could not find any output device
- `UnsupportedSampleFormat` - New cpal sample format that rodio does not yet support please open

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## rodio::stream::MixerDeviceSink

*Struct*

`cpal::Stream` container. Use `mixer()` method to control output.

<div class="warning">When dropped playback will end, and the associated
OS-Sink will be disposed</div>

# Note
On drop this will print a message to stderr or emit a log msg when tracing is
enabled. Though we recommend you do not you can disable that print/log with:
[`MixerDeviceSink::log_on_drop(false)`](MixerDeviceSink::log_on_drop).
If the `DeviceSink` is dropped because the program is panicking we do not print
or log anything.

# Example
```no_run
# use rodio::DeviceSinkBuilder;
# fn main() -> Result<(), Box<dyn std::error::Error>> {
let mut handle = DeviceSinkBuilder::open_default_sink()?;
handle.log_on_drop(false); // Not recommended during development
println!("Output config: {:?}", handle.config());
let mixer = handle.mixer();
# Ok(())
# }
```

**Methods:**

- `fn mixer(self: &Self) -> &Mixer` - Access the sink's mixer.
- `fn config(self: &Self) -> &DeviceSinkConfig` - Access the sink's config.
- `fn log_on_drop(self: & mut Self, enabled: bool)` - When [`MixerDeviceSink`] is dropped a message is logged to stderr or

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## rodio::stream::PlayError

*Enum*

An error occurred while attempting to play a sound.

**Variants:**
- `DecoderError(decoder::DecoderError)` - Attempting to decode the audio failed.
- `NoDevice` - The output device was lost.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: decoder::DecoderError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## rodio::stream::play

*Function*

A convenience function. Plays a sound once.
Returns a `Player` that can be used to control the sound.

```rust
fn play<R>(mixer: &crate::mixer::Mixer, input: R) -> Result<crate::player::Player, PlayError>
```



## rodio::stream::supported_output_configs

*Function*

Return all formats supported by the device.

```rust
fn supported_output_configs(device: &cpal::Device) -> Result<impl Trait, DeviceSinkError>
```



