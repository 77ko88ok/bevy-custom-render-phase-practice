**bevy_curve > cores**

# Module: cores

## Contents

**Structs**

- [`ChunkedUnevenCore`](#chunkedunevencore) - The data core of a curve using uneven samples (i.e. keyframes), where each sample time
- [`EvenCore`](#evencore) - The data core of a curve derived from evenly-spaced samples. The intention is to use this
- [`UnevenCore`](#unevencore) - The data core of a curve defined by unevenly-spaced samples or keyframes. The intention is to

**Enums**

- [`ChunkedUnevenCoreError`](#chunkedunevencoreerror) - An error that indicates that a [`ChunkedUnevenCore`] could not be formed.
- [`EvenCoreError`](#evencoreerror) - An error indicating that an [`EvenCore`] could not be constructed.
- [`InterpolationDatum`](#interpolationdatum) - This type expresses the relationship of a value to a fixed collection of values. It is a kind
- [`UnevenCoreError`](#unevencoreerror) - An error indicating that an [`UnevenCore`] could not be constructed.

**Functions**

- [`even_interp`](#even_interp) - Given a domain and a number of samples taken over that interval, return an [`InterpolationDatum`]
- [`uneven_interp`](#uneven_interp) - Given a list of `times` and a target value, get the interpolation relationship for the

---

## bevy_curve::cores::ChunkedUnevenCore

*Struct*

The data core of a curve using uneven samples (i.e. keyframes), where each sample time
yields some fixed number of values — the [sampling width]. This may serve as storage for
curves that yield vectors or iterators, and in some cases, it may be useful for cache locality
if the sample type can effectively be encoded as a fixed-length slice of values.

[sampling width]: ChunkedUnevenCore::width

**Generic Parameters:**
- T

**Fields:**
- `times: alloc::vec::Vec<f32>` - The times, one for each sample.
- `values: alloc::vec::Vec<T>` - The values that are used in sampling. Each width-worth of these correspond to a single sample.

**Methods:**

- `fn new<impl IntoIterator<Item = f32>, impl IntoIterator<Item = T>>(times: impl Trait, values: impl Trait, width: usize) -> Result<Self, ChunkedUnevenCoreError>` - Create a new [`ChunkedUnevenCore`]. The given `times` are sorted, filtered to finite times,
- `fn new_width_inferred<impl IntoIterator<Item = f32>, impl IntoIterator<Item = T>>(times: impl Trait, values: impl Trait) -> Result<Self, ChunkedUnevenCoreError>` - Create a new [`ChunkedUnevenCore`], inferring the width from the sizes of the inputs.
- `fn domain(self: &Self) -> Interval` - The domain of the curve derived from this core.
- `fn width(self: &Self) -> usize` - The sample width: the number of values that are contained in each sample.
- `fn sample_interp(self: &Self, t: f32) -> InterpolationDatum<&[T]>` - Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
- `fn sample_interp_timed(self: &Self, t: f32) -> InterpolationDatum<(f32, &[T])>` - Like [`sample_interp`], but the returned values include the sample times. This can be

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_curve::cores::ChunkedUnevenCoreError

*Enum*

An error that indicates that a [`ChunkedUnevenCore`] could not be formed.

**Variants:**
- `ZeroWidth` - The width of a `ChunkedUnevenCore` cannot be zero.
- `NotEnoughSamples{ samples: usize }` - At least two sample times are necessary to interpolate in `ChunkedUnevenCore`.
- `MismatchedLengths{ expected: usize, actual: usize }` - The length of the value buffer is supposed to be the `width` times the number of samples.
- `NonDivisibleLengths{ values_len: usize, times_len: usize }` - Tried to infer the width, but the ratio of lengths wasn't an integer, so no such length exists.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::cores::EvenCore

*Struct*

The data core of a curve derived from evenly-spaced samples. The intention is to use this
in addition to explicit or inferred interpolation information in user-space in order to
implement curves using [`domain`] and [`sample_with`].

The internals are made transparent to give curve authors freedom, but [the provided constructor]
enforces the required invariants, and the methods maintain those invariants.

[the provided constructor]: EvenCore::new
[`domain`]: EvenCore::domain
[`sample_with`]: EvenCore::sample_with

# Example
```rust
# use bevy_curve::prelude::*;
# use bevy_curve::cores::*;
// Let's make a curve that interpolates evenly spaced samples using either linear interpolation
// or step "interpolation" — i.e. just using the most recent sample as the source of truth.
enum InterpolationMode {
    Linear,
    Step,
}

// Linear interpolation mode is driven by a trait.
trait LinearInterpolate {
    fn lerp(&self, other: &Self, t: f32) -> Self;
}

// Step interpolation just uses an explicit function.
fn step<T: Clone>(first: &T, second: &T, t: f32) -> T {
    if t >= 1.0 {
        second.clone()
    } else {
        first.clone()
    }
}

// Omitted: Implementing `LinearInterpolate` on relevant types; e.g. `f32`, `Vec3`, and so on.

// The curve itself uses `EvenCore` to hold the evenly-spaced samples, and the `sample_with`
// function will do all the work of interpolating once given a function to do it with.
struct MyCurve<T> {
    core: EvenCore<T>,
    interpolation_mode: InterpolationMode,
}

impl<T> Curve<T> for MyCurve<T>
where
    T: LinearInterpolate + Clone,
{
    fn domain(&self) -> Interval {
        self.core.domain()
    }
     
    fn sample_unchecked(&self, t: f32) -> T {
        // To sample this curve, check the interpolation mode and dispatch accordingly.
        match self.interpolation_mode {
            InterpolationMode::Linear => self.core.sample_with(t, <T as LinearInterpolate>::lerp),
            InterpolationMode::Step => self.core.sample_with(t, step),
        }
    }
}
```

**Generic Parameters:**
- T

**Fields:**
- `domain: super::interval::Interval` - The domain over which the samples are taken, which corresponds to the domain of the curve
- `samples: alloc::vec::Vec<T>` - The samples that are interpolated to extract values.

**Methods:**

- `fn new<impl IntoIterator<Item = T>>(domain: Interval, samples: impl Trait) -> Result<Self, EvenCoreError>` - Create a new [`EvenCore`] from the specified `domain` and `samples`. The samples are
- `fn domain(self: &Self) -> Interval` - The domain of the curve derived from this core.
- `fn sample_with<I>(self: &Self, t: f32, interpolation: I) -> T` - Obtain a value from the held samples using the given `interpolation` to interpolate
- `fn sample_interp(self: &Self, t: f32) -> InterpolationDatum<&T>` - Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
- `fn sample_interp_timed(self: &Self, t: f32) -> InterpolationDatum<(f32, &T)>` - Like [`sample_interp`], but the returned values include the sample times. This can be

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



## bevy_curve::cores::EvenCoreError

*Enum*

An error indicating that an [`EvenCore`] could not be constructed.

**Variants:**
- `NotEnoughSamples{ samples: usize }` - Not enough samples were provided.
- `UnboundedDomain` - Unbounded domains are not compatible with `EvenCore`.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::cores::InterpolationDatum

*Enum*

This type expresses the relationship of a value to a fixed collection of values. It is a kind
of summary used intermediately by sampling operations.

**Generic Parameters:**
- T

**Variants:**
- `Exact(T)` - This value lies exactly on a value in the family.
- `LeftTail(T)` - This value is off the left tail of the family; the inner value is the family's leftmost.
- `RightTail(T)` - This value is off the right tail of the family; the inner value is the family's rightmost.
- `Between(T, T, f32)` - This value lies on the interior, in between two points, with a third parameter expressing

**Methods:**

- `fn map<S, impl Fn(T) -> S>(self: Self, f: impl Trait) -> InterpolationDatum<S>` - Map all values using a given function `f`, leaving the interpolation parameters in any

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_curve::cores::UnevenCore

*Struct*

The data core of a curve defined by unevenly-spaced samples or keyframes. The intention is to
use this in concert with implicitly or explicitly-defined interpolation in user-space in
order to implement the curve interface using [`domain`] and [`sample_with`].

The internals are made transparent to give curve authors freedom, but [the provided constructor]
enforces the required invariants, and the methods maintain those invariants.

# Example
```rust
# use bevy_curve::prelude::*;
# use bevy_curve::cores::*;
// Let's make a curve formed by interpolating rotations.
// We'll support two common modes of interpolation:
// - Normalized linear: First do linear interpolation, then normalize to get a valid rotation.
// - Spherical linear: Interpolate through valid rotations with constant angular velocity.
enum InterpolationMode {
    NormalizedLinear,
    SphericalLinear,
}

// Our interpolation modes will be driven by traits.
trait NormalizedLinearInterpolate {
    fn nlerp(&self, other: &Self, t: f32) -> Self;
}

trait SphericalLinearInterpolate {
    fn slerp(&self, other: &Self, t: f32) -> Self;
}

// Omitted: These traits would be implemented for `Rot2`, `Quat`, and other rotation representations.

// The curve itself just needs to use the curve core for keyframes, `UnevenCore`, which handles
// everything except for the explicit interpolation used.
struct RotationCurve<T> {
    core: UnevenCore<T>,
    interpolation_mode: InterpolationMode,
}

impl<T> Curve<T> for RotationCurve<T>
where
    T: NormalizedLinearInterpolate + SphericalLinearInterpolate + Clone,
{
    fn domain(&self) -> Interval {
        self.core.domain()
    }
     
    fn sample_unchecked(&self, t: f32) -> T {
        // To sample the curve, we just look at the interpolation mode and
        // dispatch accordingly.
        match self.interpolation_mode {
            InterpolationMode::NormalizedLinear =>
                self.core.sample_with(t, <T as NormalizedLinearInterpolate>::nlerp),
            InterpolationMode::SphericalLinear =>
                self.core.sample_with(t, <T as SphericalLinearInterpolate>::slerp),
        }
    }
}
```

[`domain`]: UnevenCore::domain
[`sample_with`]: UnevenCore::sample_with
[the provided constructor]: UnevenCore::new

**Generic Parameters:**
- T

**Fields:**
- `times: alloc::vec::Vec<f32>` - The times for the samples of this curve.
- `samples: alloc::vec::Vec<T>` - The samples corresponding to the times for this curve.

**Methods:**

- `fn new<impl IntoIterator<Item = (f32, T)>>(timed_samples: impl Trait) -> Result<Self, UnevenCoreError>` - Create a new [`UnevenCore`]. The given samples are filtered to finite times and
- `fn domain(self: &Self) -> Interval` - The domain of the curve derived from this core.
- `fn sample_with<I>(self: &Self, t: f32, interpolation: I) -> T` - Obtain a value from the held samples using the given `interpolation` to interpolate
- `fn sample_interp(self: &Self, t: f32) -> InterpolationDatum<&T>` - Given a time `t`, obtain a [`InterpolationDatum`] which governs how interpolation might recover
- `fn sample_interp_timed(self: &Self, t: f32) -> InterpolationDatum<(f32, &T)>` - Like [`sample_interp`], but the returned values include the sample times. This can be
- `fn map_sample_times<impl Fn(f32) -> f32>(self: Self, f: impl Trait) -> UnevenCore<T>` - This core, but with the sample times moved by the map `f`.

**Trait Implementations:**

- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`



## bevy_curve::cores::UnevenCoreError

*Enum*

An error indicating that an [`UnevenCore`] could not be constructed.

**Variants:**
- `NotEnoughSamples{ samples: usize }` - Not enough samples were provided.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::cores::even_interp

*Function*

Given a domain and a number of samples taken over that interval, return an [`InterpolationDatum`]
that governs how samples are extracted relative to the stored data.

`domain` must be a bounded interval (i.e. `domain.is_bounded() == true`).

`samples` must be at least 2.

This function will never panic, but it may return invalid indices if its assumptions are violated.

```rust
fn even_interp(domain: super::interval::Interval, samples: usize, t: f32) -> InterpolationDatum<usize>
```



## bevy_curve::cores::uneven_interp

*Function*

Given a list of `times` and a target value, get the interpolation relationship for the
target value in terms of the indices of the starting list. In a sense, this encapsulates the
heart of uneven/keyframe sampling.

`times` is assumed to be sorted, deduplicated, and consisting only of finite values. It is also
assumed to contain at least two values.

# Panics
This function will panic if `times` contains NAN.

```rust
fn uneven_interp(times: &[f32], t: f32) -> InterpolationDatum<usize>
```



