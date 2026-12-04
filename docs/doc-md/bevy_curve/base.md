**bevy_curve > base**

# Module: base

## Contents

**Enums**

- [`ChainError`](#chainerror) - An error indicating that an end-to-end composition couldn't be performed because of
- [`LinearReparamError`](#linearreparamerror) - An error indicating that a linear reparameterization couldn't be performed because of
- [`PingPongError`](#pingpongerror) - An error indicating that a ping ponging of a curve couldn't be performed because of
- [`RepeatError`](#repeaterror) - An error indicating that a repetition of a curve couldn't be performed because of malformed
- [`ResamplingError`](#resamplingerror) - An error indicating that a resampling operation could not be performed because of
- [`ReverseError`](#reverseerror) - An error indicating that a reversion of a curve couldn't be performed because of

**Traits**

- [`Curve`](#curve) - A trait for a type that can represent values of type `T` parametrized over a fixed interval.
- [`CurveExt`](#curveext) - Extension trait implemented by [curves], allowing access to a number of adaptors and
- [`CurveResampleExt`](#curveresampleext) - Extension trait implemented by [curves], allowing access to generic resampling methods as

---

## bevy_curve::base::ChainError

*Enum*

An error indicating that an end-to-end composition couldn't be performed because of
malformed inputs.

**Variants:**
- `FirstEndInfinite` - The right endpoint of the first curve was infinite.
- `SecondStartInfinite` - The left endpoint of the second curve was infinite.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::base::Curve

*Trait*

A trait for a type that can represent values of type `T` parametrized over a fixed interval.

Typical examples of this are actual geometric curves where `T: VectorSpace`, but other kinds
of output data can be represented as well. See the [module-level documentation] for details.

[module-level documentation]: super

**Methods:**

- `domain`: The interval over which this curve is parametrized.
- `sample_unchecked`: Sample a point on this curve at the parameter value `t`, extracting the associated value.
- `sample`: Sample a point on this curve at the parameter value `t`, returning `None` if the point is
- `sample_clamped`: Sample a point on this curve at the parameter value `t`, clamping `t` to lie inside the



## bevy_curve::base::CurveExt

*Trait*

Extension trait implemented by [curves], allowing access to a number of adaptors and
convenience methods.

This trait is automatically implemented for all curves that are `Sized`. In particular,
it is implemented for types like `Box<dyn Curve<T>>`. `CurveExt` is not dyn-compatible
itself.

For more information, see the [module-level documentation].

[curves]: Curve
[module-level documentation]: super

**Methods:**

- `sample_iter`: Sample a collection of `n >= 0` points on this curve at the parameter values `t_n`,
- `sample_iter_unchecked`: Sample a collection of `n >= 0` points on this curve at the parameter values `t_n`,
- `sample_iter_clamped`: Sample a collection of `n >= 0` points on this curve at the parameter values `t_n`,
- `map`: Create a new curve by mapping the values of this curve via a function `f`; i.e., if the
- `reparametrize`: Create a new [`Curve`] whose parameter space is related to the parameter space of this curve
- `reparametrize_linear`: Linearly reparametrize this [`Curve`], producing a new curve whose domain is the given
- `reparametrize_by_curve`: Reparametrize this [`Curve`] by sampling from another curve.
- `graph`: Create a new [`Curve`] which is the graph of this one; that is, its output echoes the sample
- `zip`: Create a new [`Curve`] by zipping this curve together with another.
- `chain`: Create a new [`Curve`] by composing this curve end-to-start with another, producing another curve
- `reverse`: Create a new [`Curve`] inverting this curve on the x-axis, producing another curve with
- `repeat`: Create a new [`Curve`] repeating this curve `N` times, producing another curve with outputs
- `forever`: Create a new [`Curve`] repeating this curve forever, producing another curve with
- `ping_pong`: Create a new [`Curve`] chaining the original curve with its inverse, producing
- `chain_continue`: Create a new [`Curve`] by composing this curve end-to-start with another, producing another
- `samples`: Extract an iterator over evenly-spaced samples from this curve.
- `by_ref`: Borrow this curve rather than taking ownership of it. This is essentially an alias for a
- `flip`: Flip this curve so that its tuple output is arranged the other way.



## bevy_curve::base::CurveResampleExt

*Trait*

Extension trait implemented by [curves], allowing access to generic resampling methods as
well as those based on [stable interpolation].

This trait is automatically implemented for all curves.

For more information, see the [module-level documentation].

[curves]: Curve
[stable interpolation]: bevy_math::StableInterpolate
[module-level documentation]: super

**Methods:**

- `resample`: Resample this [`Curve`] to produce a new one that is defined by interpolation over equally
- `resample_auto`: Resample this [`Curve`] to produce a new one that is defined by interpolation over equally
- `resample_uneven`: Resample this [`Curve`] to produce a new one that is defined by interpolation over samples
- `resample_uneven_auto`: Resample this [`Curve`] to produce a new one that is defined by [automatic interpolation] over



## bevy_curve::base::LinearReparamError

*Enum*

An error indicating that a linear reparameterization couldn't be performed because of
malformed inputs.

**Variants:**
- `SourceCurveUnbounded` - The source curve that was to be reparametrized had unbounded domain.
- `TargetIntervalUnbounded` - The target interval for reparameterization was unbounded.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::base::PingPongError

*Enum*

An error indicating that a ping ponging of a curve couldn't be performed because of
malformed inputs.

**Variants:**
- `SourceDomainEndInfinite` - The source curve that was to be ping ponged had unbounded domain end.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::base::RepeatError

*Enum*

An error indicating that a repetition of a curve couldn't be performed because of malformed
inputs.

**Variants:**
- `SourceDomainUnbounded` - The source curve that was to be repeated had unbounded domain.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::base::ResamplingError

*Enum*

An error indicating that a resampling operation could not be performed because of
malformed inputs.

**Variants:**
- `NotEnoughSamples(usize)` - This resampling operation was not provided with enough samples to have well-formed output.
- `UnboundedDomain` - This resampling operation failed because of an unbounded interval.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_curve::base::ReverseError

*Enum*

An error indicating that a reversion of a curve couldn't be performed because of
malformed inputs.

**Variants:**
- `SourceDomainEndInfinite` - The source curve that was to be reversed had unbounded domain end.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



