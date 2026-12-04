**gilrs > ff > effect_source**

# Module: ff::effect_source

## Contents

**Enums**

- [`DistanceModel`](#distancemodel) - Specifies how distance between effect source and listener attenuates effect.
- [`DistanceModelError`](#distancemodelerror) - Error that can be returned when passing [`DistanceModel`](struct.DistanceModel.html) with

---

## gilrs::ff::effect_source::DistanceModel

*Enum*

Specifies how distance between effect source and listener attenuates effect.

They are based on
[OpenAL Specification](http://openal.org/documentation/openal-1.1-specification.pdf) (chapter
3.4), but the best way to see how they differ is to run `ff_pos` example.

Make sure that all parameters are ≥ 0. Additionally `Linear` and `LinearClamped` models don't
like if `ref_distance == max_distance` while others would prefer `ref_distance > 0`.

**Variants:**
- `None` - Effect is not attenuated by distance.
- `Linear{ ref_distance: f32, rolloff_factor: f32, max_distance: f32 }` - Linear distance model.
- `LinearClamped{ ref_distance: f32, rolloff_factor: f32, max_distance: f32 }` - Linear distance clamped model.
- `Inverse{ ref_distance: f32, rolloff_factor: f32 }` - Inverse distance model.
- `InverseClamped{ ref_distance: f32, rolloff_factor: f32, max_distance: f32 }` - Inverse distance clamped model.
- `Exponential{ ref_distance: f32, rolloff_factor: f32 }` - Exponential distance model.
- `ExponentialClamped{ ref_distance: f32, rolloff_factor: f32, max_distance: f32 }` - Exponential distance clamped model.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## gilrs::ff::effect_source::DistanceModelError

*Enum*

Error that can be returned when passing [`DistanceModel`](struct.DistanceModel.html) with
invalid value.

**Variants:**
- `InvalidReferenceDistance` - Reference distance is < 0.
- `InvalidRolloffFactor` - Rolloff factor is < 0.
- `InvalidMaxDistance` - Max distance is < 0.
- `InvalidModelParameter` - Possible divide by zero

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



