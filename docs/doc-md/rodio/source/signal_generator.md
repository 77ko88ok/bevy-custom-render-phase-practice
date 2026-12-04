**rodio > source > signal_generator**

# Module: source::signal_generator

## Contents

**Structs**

- [`SignalGenerator`](#signalgenerator) - An infinite source that produces one of a selection of test waveforms.

**Enums**

- [`Function`](#function) - Waveform functions.

**Type Aliases**

- [`GeneratorFunction`](#generatorfunction) - Generator function.

---

## rodio::source::signal_generator::Function

*Enum*

Waveform functions.

**Variants:**
- `Sine` - A sinusoidal waveform.
- `Triangle` - A triangle waveform.
- `Square` - A square wave, rising edge at t=0.
- `Sawtooth` - A rising sawtooth wave.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## rodio::source::signal_generator::GeneratorFunction

*Type Alias*: `fn(...)`

Generator function.

A generator function is the core of a signal generator, the `SignalGenerator` type uses these
function to create periodic waveforms.

# Arguments
 *  A `Float` representing a time in the signal to generate. The scale of this variable is
    normalized to the period of the signal, such that "0.0" is time zero, "1.0" is one period of
    the signal, "2.0" is two periods and so on. This function should be written to accept any
    float in the range (`Float::MIN`, `Float::MAX`) but `SignalGenerator` will only pass values in
    (0.0, 1.0) to mitigate floating point error.

# Returns

A `Sample` (Float) representing the signal level at the passed time. This value should be normalized
in the range [-1.0,1.0].



## rodio::source::signal_generator::SignalGenerator

*Struct*

An infinite source that produces one of a selection of test waveforms.

**Methods:**

- `fn new(sample_rate: SampleRate, frequency: f32, f: Function) -> Self` - Create a new `SignalGenerator` object that generates an endless waveform
- `fn with_function(sample_rate: SampleRate, frequency: f32, generator_function: GeneratorFunction) -> Self` - Create a new `SignalGenerator` object that generates an endless waveform

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Sample>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, duration: Duration) -> Result<(), SeekError>`



