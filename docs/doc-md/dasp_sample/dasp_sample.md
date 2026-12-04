**dasp_sample**

# Module: dasp_sample

## Contents

**Modules**

- [`conv`](#conv) - Pure functions and traits for converting between i8, i16, I24, i32, I48, i64, u8, u16, U24,
- [`types`](#types) - A collection of custom, non-std **Sample** types.

**Traits**

- [`FloatSample`](#floatsample) - Sample format types represented as floating point numbers.
- [`Sample`](#sample) - A trait for working generically across different **Sample** format types.
- [`SignedSample`](#signedsample) - Integral and floating-point **Sample** format types whose equilibrium is at 0.

---

## dasp_sample::FloatSample

*Trait*

Sample format types represented as floating point numbers.

**Sample**s often need to be converted to some mutual **FloatSample** type for signal scaling
and modulation.

**Methods:**

- `IDENTITY`: Represents the multiplicative identity of the floating point signal.
- `sample_sqrt`: Calculate the square root of `Self`.



## dasp_sample::Sample

*Trait*

A trait for working generically across different **Sample** format types.

Provides methods for converting to and from any type that implements the
[`FromSample`](./trait.FromSample.html) trait and provides methods for performing signal
amplitude addition and multiplication.

# Example

```rust
use dasp_sample::{I24, Sample};

fn main() {
    assert_eq!((-1.0).to_sample::<u8>(), 0);
    assert_eq!(0.0.to_sample::<u8>(), 128);
    assert_eq!(0i32.to_sample::<u32>(), 2_147_483_648);
    assert_eq!(I24::new(0).unwrap(), Sample::from_sample(0.0));
    assert_eq!(0.0, Sample::EQUILIBRIUM);
}
```

**Methods:**

- `Signed`: When summing two samples of a signal together, it is necessary for both samples to be
- `Float`: When multiplying two samples of a signal together, it is necessary for both samples to be
- `EQUILIBRIUM`: The equilibrium value for the wave that this `Sample` type represents. This is normally the
- `IDENTITY`: The multiplicative identity of the signal.
- `to_sample`: Convert `self` to any type that implements `FromSample<Self>`.
- `from_sample`: Create a `Self` from any type that implements `ToSample<Self>`.
- `to_signed_sample`: Converts `self` to the equivalent `Sample` in the associated `Signed` format.
- `to_float_sample`: Converts `self` to the equivalent `Sample` in the associated `Float` format.
- `add_amp`: Adds (or "offsets") the amplitude of the `Sample` by the given signed amplitude.
- `mul_amp`: Multiplies (or "scales") the amplitude of the `Sample` by the given float amplitude.



## dasp_sample::SignedSample

*Trait*

Integral and floating-point **Sample** format types whose equilibrium is at 0.

**Sample**s often need to be converted to some mutual **SignedSample** type for signal
addition.



## Module: conv

Pure functions and traits for converting between i8, i16, I24, i32, I48, i64, u8, u16, U24,
u32, U48, u64, f32 and f64.

Each conversion function is performance focused, memory-sensitive and expects that the user has
validated their input prior to the function call.

No conversion function will ever cast to a type with a size in bytes larger than the largest
between the source and target sample types.

The conversion functions do *not* check the range of incoming values for floating point values
or any of the custom `I24`, `U24`, `I48` and `U48` types.

Note that floating point conversions use the range -1.0 <= v < 1.0:
`(1.0 as f64).to_sample::<i16>()` will overflow!



## Module: types

A collection of custom, non-std **Sample** types.



