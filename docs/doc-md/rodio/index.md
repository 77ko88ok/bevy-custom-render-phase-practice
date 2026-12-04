# rodio

Audio playback library.

The main concept of this library is the [`Source`] trait, which
represents a sound (streaming or not). In order to play a sound, there are three steps:

- Get an OS-Sink handle to a physical device. For example, get a sink to the system's
  default sound device with [`DeviceSinkBuilder::open_default_sink()`].
- Create an object that represents the streaming sound. It can be a sine wave, a buffer, a
  [`decoder`], etc. or even your own type that implements the [`Source`] trait.
- Add the source to the OS-Sink using [`MixerDeviceSink::mixer()`]
  on the OS-Sink handle.

Here is a complete example of how you would play an audio file:

```no_run
use std::fs::File;
use rodio::{Decoder, MixerDeviceSink, source::Source};

// Get an OS-Sink handle to the default physical sound device.
// Note that the playback stops when the handle is dropped.//!
let handle = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("open default audio stream");
let player = rodio::Player::connect_new(&handle.mixer());
// Load a sound from a file, using a path relative to Cargo.toml
let file = File::open("examples/music.ogg").unwrap();
// Decode that sound file into a source
let source = Decoder::try_from(file).unwrap();
// Play the sound directly on the device
handle.mixer().add(source);

// The sound plays in a separate audio thread,
// so we need to keep the main thread alive while it's playing.
std::thread::sleep(std::time::Duration::from_secs(5));
```

[`rodio::play()`](crate::play) helps to simplify the above
```no_run
use std::fs::File;
use std::io::BufReader;
use rodio::{Decoder, MixerDeviceSink, source::Source};

// Get an OS-Sink handle to the default physical sound device.
// Note that the playback stops when the sink_handle is dropped.
let sink_handle = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("open default audio stream");

// Load a sound from a file, using a path relative to Cargo.toml
let file = BufReader::new(File::open("examples/music.ogg").unwrap());
// Note that the playback stops when the player is dropped
let player = rodio::play(&sink_handle.mixer(), file).unwrap();

// The sound plays in a separate audio thread,
// so we need to keep the main thread alive while it's playing.
std::thread::sleep(std::time::Duration::from_secs(5));
```


## Player

In order to make it easier to control the playback, the rodio library also provides a type
named [`Player`] which represents an audio track. [`Player`] plays its input sources sequentially,
one after another. To play sounds in simultaneously in parallel, use [`mixer::Mixer`] instead.

To play a song Create a [`Player`], connect it to the OS-Sink,
and [`.append()`](Player::append) your sound to it.

```no_run
use std::time::Duration;
use rodio::{MixerDeviceSink, Player};
use rodio::source::{SineWave, Source};

// _stream must live as long as the sink
let handle = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("open default audio stream");
let player = rodio::Player::connect_new(&handle.mixer());

// Add a dummy source of the sake of the example.
let source = SineWave::new(440.0).take_duration(Duration::from_secs_f32(0.25)).amplify(0.20);
player.append(source);

// The sound plays in a separate thread. This call will block the current thread until the
// player has finished playing all its queued sounds.
player.sleep_until_end();
```

The [`append`](Player::append) method will add the sound at the end of the
player. It will be played when all the previous sounds have been played. If you want multiple
sounds to play simultaneously consider building your own [`Player`] from rodio parts.

The [`Player`] type also provides utilities such as playing/pausing or controlling the volume.

<div class="warning">Note that playback through Player will end if the associated
DeviceSink is dropped.</div>

## Filters

The [`Source`] trait provides various filters, similar to the standard [`Iterator`] trait.

Example:

```
use rodio::Source;
use std::time::Duration;

// Repeats the first five seconds of the sound forever.
# let source = rodio::source::SineWave::new(440.0);
let source = source.take_duration(Duration::from_secs(5)).repeat_infinite();
```

## Decoder Backends

[Symphonia](https://github.com/pdeljanov/Symphonia) is the default decoder library.
Rodio supports enabling all of Symphonia's codecs using the `symphonia-all` feature
or enabling specific codecs using one of the `symphonia-{codec name}` features.
By default, decoders for the most common file types (flac, mp3, mp4, vorbis, wav) are enabled.

### Alternative Decoders

Alternative decoder libraries are available for some filetypes:

- claxon (flac)
- hound (wav)
- lewton (vorbis)
- minimp3 (mp3)

Symphonia is recommended for most usage. However, the alternative decoders are all licensed
under either MIT or Apache 2.0 while Symphonia is licensed under MPL-2.0, so
this may be a factor if you have strict licensing requirements.

If you enable one of these, you may want to set `default-features = false`
to avoid adding extra crates to your binary.
See the [available feature flags](https://docs.rs/crate/rodio/latest/features) for all options.

## Optional Features

Rodio provides several optional features that are guarded with feature gates.

### Feature "tracing"

The "tracing" feature replaces the print to stderr when a stream error happens with a
recording an error event with tracing.

### Feature "noise"

The "noise" feature adds support for white and pink noise sources. This feature requires the
"rand" crate.

### Feature "playback"

The "playback" feature adds support for playing audio. This feature requires the "cpal" crate.

### Feature "64bit"

The "64bit" feature enables 64-bit sample precision using `f64` for audio samples and most
internal calculations. By default, rodio uses 32-bit floats (`f32`), which offers better
performance and is sufficient for most use cases. The 64-bit mode addresses precision drift
when chaining many audio operations together and in long-running signal generators where
phase errors compound over time.

## How it works under the hood

Rodio spawns a background thread that is dedicated to reading from the sources and sending
the output to the device. Whenever you give up ownership of a [`Source`] in order to play it,
it is sent to this background thread where it will be read by rodio.

All the sounds are mixed together by rodio before being sent to the operating system or the
hardware. Therefore, there is no restriction on the number of sounds that play simultaneously or
on the number of sinks that can be created (except for the fact that creating too many will slow
down your program).

## Modules

### [`rodio`](rodio.md)

*1 macro, 9 modules*

### [`buffer`](buffer.md)

*1 struct*

### [`common`](common.md)

*5 type aliases*

### [`conversions::channels`](conversions/channels.md)

*1 struct*

### [`conversions::sample`](conversions/sample.md)

*1 struct*

### [`conversions::sample_rate`](conversions/sample_rate.md)

*1 struct*

### [`decoder`](decoder.md)

*1 enum, 1 module, 2 structs*

### [`decoder::builder`](decoder/builder.md)

*2 structs*

### [`math`](math.md)

*2 functions*

### [`mixer`](mixer.md)

*1 function, 2 structs*

### [`player`](player.md)

*1 struct*

### [`player::Player`](player/Player.md)

*3 functions*

### [`queue`](queue.md)

*1 function, 2 structs*

### [`source`](source.md)

*1 enum, 1 trait*

### [`source::agc`](source/agc.md)

*2 structs*

### [`source::amplify`](source/amplify.md)

*1 struct*

### [`source::blt`](source/blt.md)

*1 struct*

### [`source::buffered`](source/buffered.md)

*1 struct*

### [`source::channel_volume`](source/channel_volume.md)

*1 struct*

### [`source::channel_volume::ChannelVolume`](source/channel_volume/ChannelVolume.md)

*1 function*

### [`source::chirp`](source/chirp.md)

*1 function, 1 struct*

### [`source::crossfade`](source/crossfade.md)

*1 type alias*

### [`source::delay`](source/delay.md)

*1 struct*

### [`source::distortion`](source/distortion.md)

*1 struct*

### [`source::done`](source/done.md)

*1 struct*

### [`source::empty`](source/empty.md)

*1 struct*

### [`source::empty_callback`](source/empty_callback.md)

*1 struct*

### [`source::fadein`](source/fadein.md)

*1 struct*

### [`source::fadeout`](source/fadeout.md)

*1 struct*

### [`source::from_factory`](source/from_factory.md)

*1 function, 1 struct*

### [`source::from_iter`](source/from_iter.md)

*1 function, 1 struct*

### [`source::limit`](source/limit.md)

*2 structs*

### [`source::linear_ramp`](source/linear_ramp.md)

*1 struct*

### [`source::mix`](source/mix.md)

*1 struct*

### [`source::pausable`](source/pausable.md)

*1 struct*

### [`source::pausable::Pausable`](source/pausable/Pausable.md)

*2 functions*

### [`source::periodic`](source/periodic.md)

*1 struct*

### [`source::position`](source/position.md)

*1 struct*

### [`source::position::TrackPosition`](source/position/TrackPosition.md)

*1 function*

### [`source::repeat`](source/repeat.md)

*1 struct*

### [`source::sawtooth`](source/sawtooth.md)

*1 struct*

### [`source::signal_generator`](source/signal_generator.md)

*1 enum, 1 struct, 1 type alias*

### [`source::sine`](source/sine.md)

*1 struct*

### [`source::skip`](source/skip.md)

*1 struct*

### [`source::skippable`](source/skippable.md)

*1 struct*

### [`source::skippable::Skippable`](source/skippable/Skippable.md)

*1 function*

### [`source::spatial`](source/spatial.md)

*1 struct*

### [`source::speed`](source/speed.md)

*1 struct*

### [`source::square`](source/square.md)

*1 struct*

### [`source::stoppable`](source/stoppable.md)

*1 struct*

### [`source::take`](source/take.md)

*1 struct*

### [`source::triangle`](source/triangle.md)

*1 struct*

### [`source::uniform`](source/uniform.md)

*1 struct*

### [`source::zero`](source/zero.md)

*1 struct*

### [`source::zero::Zero`](source/zero/Zero.md)

*2 functions*

### [`spatial_player`](spatial_player.md)

*1 struct*

### [`static_buffer`](static_buffer.md)

*1 struct*

### [`stream`](stream.md)

*2 enums, 2 functions, 3 structs*

### [`stream::DeviceSinkBuilder`](stream/DeviceSinkBuilder.md)

*3 functions*

### [`stream::MixerDeviceSink`](stream/MixerDeviceSink.md)

*2 functions*

