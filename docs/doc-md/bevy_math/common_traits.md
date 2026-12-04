**bevy_math > common_traits**

# Module: common_traits

## Contents

**Structs**

- [`MismatchedUnitsError`](#mismatchedunitserror) - Error produced when the values to be interpolated are not in the same units.
- [`Sum`](#sum) - A type consisting of formal sums of elements from `V` and `W`. That is,
- [`WithDerivative`](#withderivative) - A value with its derivative.
- [`WithTwoDerivatives`](#withtwoderivatives) - A value together with its first and second derivatives.

**Enums**

- [`VecInterpolateError`](#vecinterpolateerror) - Errors produced when interpolating dynamically-sized arrays

**Traits**

- [`HasTangent`](#hastangent) - A type that has tangents.
- [`NormedVectorSpace`](#normedvectorspace) - A type that supports the operations of a normed vector space; i.e. a norm operation in addition
- [`ScalarField`](#scalarfield) - A type that supports the operations of a scalar field. An implementation should support:
- [`StableInterpolate`](#stableinterpolate) - A type with a natural interpolation that provides strong subdivision guarantees.
- [`TryStableInterpolate`](#trystableinterpolate) - A trait that indicates that a value _may_ be interpolable via [`StableInterpolate`]. An
- [`VectorSpace`](#vectorspace) - A type that supports the mathematical operations of a real vector space, irrespective of dimension.

---

## bevy_math::common_traits::HasTangent

*Trait*

A type that has tangents.

**Methods:**

- `Tangent`: The tangent type.



## bevy_math::common_traits::MismatchedUnitsError

*Struct*

Error produced when the values to be interpolated are not in the same units.

**Unit Struct**

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_math::common_traits::NormedVectorSpace

*Trait*

A type that supports the operations of a normed vector space; i.e. a norm operation in addition
to those of [`VectorSpace`]. Specifically, the implementor must guarantee that the following
relationships hold, within the limitations of floating point arithmetic:
- (Nonnegativity) For all `v: Self`, `v.norm() >= 0.0`.
- (Positive definiteness) For all `v: Self`, `v.norm() == 0.0` implies `v == Self::ZERO`.
- (Absolute homogeneity) For all `c: Self::Scalar`, `v: Self`, `(v * c).norm() == v.norm() * c.abs()`.
- (Triangle inequality) For all `v, w: Self`, `(v + w).norm() <= v.norm() + w.norm()`.

Note that, because implementing types use floating point arithmetic, they are not required to actually
implement `PartialEq` or `Eq`.

**Methods:**

- `norm`: The size of this element. The return value should always be nonnegative.
- `norm_squared`: The squared norm of this element. Computing this is often faster than computing
- `distance`: The distance between this element and another, as determined by the norm.
- `distance_squared`: The squared distance between this element and another, as determined by the norm. Note that



## bevy_math::common_traits::ScalarField

*Trait*

A type that supports the operations of a scalar field. An implementation should support:
- Addition and subtraction
- Multiplication and division
- Negation
- Zero (additive identity)
- One (multiplicative identity)

Within the limitations of floating point arithmetic, all the following are required to hold:
- (Associativity of addition) For all `u, v, w: Self`, `(u + v) + w == u + (v + w)`.
- (Commutativity of addition) For all `u, v: Self`, `u + v == v + u`.
- (Additive identity) For all `v: Self`, `v + Self::ZERO == v`.
- (Additive inverse) For all `v: Self`, `v - v == v + (-v) == Self::ZERO`.
- (Associativity of multiplication) For all `u, v, w: Self`, `(u * v) * w == u * (v * w)`.
- (Commutativity of multiplication) For all `u, v: Self`, `u * v == v * u`.
- (Multiplicative identity) For all `v: Self`, `v * Self::ONE == v`.
- (Multiplicative inverse) For all `v: Self`, `v / v == v * v.inverse() == Self::ONE`.
- (Distributivity over addition) For all `a, b: Self`, `u, v: Self`, `(u + v) * a == u * a + v * a`.

**Methods:**

- `ZERO`: The additive identity.
- `ONE`: The multiplicative identity.
- `recip`: The multiplicative inverse of this element. This is equivalent to `1.0 / self`.



## bevy_math::common_traits::StableInterpolate

*Trait*

A type with a natural interpolation that provides strong subdivision guarantees.

Although the only required method is `interpolate_stable`, many things are expected of it:

1. The notion of interpolation should follow naturally from the semantics of the type, so
   that inferring the interpolation mode from the type alone is sensible.

2. The interpolation recovers something equivalent to the starting value at `t = 0.0`
   and likewise with the ending value at `t = 1.0`. They do not have to be data-identical, but
   they should be semantically identical. For example, [`Quat::slerp`] doesn't always yield its
   second rotation input exactly at `t = 1.0`, but it always returns an equivalent rotation.

3. Importantly, the interpolation must be *subdivision-stable*: for any interpolation curve
   between two (unnamed) values and any parameter-value pairs `(t0, p)` and `(t1, q)`, the
   interpolation curve between `p` and `q` must be the *linear* reparameterization of the original
   interpolation curve restricted to the interval `[t0, t1]`.

The last of these conditions is very strong and indicates something like constant speed. It
is called "subdivision stability" because it guarantees that breaking up the interpolation
into segments and joining them back together has no effect.

Here is a diagram depicting it:
```text
top curve = u.interpolate_stable(v, t)

             t0 => p   t1 => q
  |-------------|---------|-------------|
0 => u         /           \          1 => v
             /               \
           /                   \
         /        linear         \
       /     reparameterization    \
     /   t = t0 * (1 - s) + t1 * s   \
   /                                   \
  |-------------------------------------|
0 => p                                1 => q

bottom curve = p.interpolate_stable(q, s)
```

Note that some common forms of interpolation do not satisfy this criterion. For example,
[`Quat::lerp`] and [`Rot2::nlerp`] are not subdivision-stable.

Furthermore, this is not to be used as a general trait for abstract interpolation.
Consumers rely on the strong guarantees in order for behavior based on this trait to be
well-behaved.

[`Quat::slerp`]: crate::Quat::slerp
[`Quat::lerp`]: crate::Quat::lerp
[`Rot2::nlerp`]: crate::Rot2::nlerp

**Methods:**

- `interpolate_stable`: Interpolate between this value and the `other` given value using the parameter `t`. At
- `interpolate_stable_assign`: A version of [`interpolate_stable`] that assigns the result to `self` for convenience.
- `smooth_nudge`: Smoothly nudge this value towards the `target` at a given decay rate. The `decay_rate`



## bevy_math::common_traits::Sum

*Struct*

A type consisting of formal sums of elements from `V` and `W`. That is,
each value `Sum(v, w)` is thought of as `v + w`, with no available
simplification. In particular, if `V` and `W` are [vector spaces], then
`Sum<V, W>` is a vector space whose dimension is the sum of those of `V`
and `W`, and the field accessors `.0` and `.1` are vector space projections.

[vector spaces]: VectorSpace

**Generic Parameters:**
- V
- W

**Tuple Struct**: `(V, W)`

**Traits:** VectorSpace, Copy

**Trait Implementations:**

- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Default**
  - `fn default() -> Self`
- **Add**
  - `fn add(self: Self, other: Self) -> <Self as >::Output`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Sub**
  - `fn sub(self: Self, other: Self) -> <Self as >::Output`
- **Neg**
  - `fn neg(self: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Mul**
  - `fn mul(self: Self, rhs: F) -> <Self as >::Output`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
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
- **Div**
  - `fn div(self: Self, rhs: F) -> <Self as >::Output`



## bevy_math::common_traits::TryStableInterpolate

*Trait*

A trait that indicates that a value _may_ be interpolable via [`StableInterpolate`]. An
interpolation may fail if the values have different units - for example, attempting to
interpolate between [`Val::Px`] and [`Val::Percent`] will fail,
even though they are the same Rust type.

Fallible interpolation can be used for animated transitions, which can be set up to fail
gracefully if the values cannot be interpolated. For example, a transition could smoothly
go from `Val::Px(10)` to `Val::Px(20)`, but if the user attempts to go from `Val::Px(10)` to
`Val::Percent(10)`, the animation player can detect the failure and simply snap to the new
value without interpolating.

An animation clip system can incorporate fallible interpolation to support a broad set of
sequenced parameter values. This can include numeric types, which always interpolate,
enum types, which may or may not interpolate depending on the units, and non-interpolable
types, which always jump immediately to the new value without interpolation. This means, for
example, that you can have an animation track whose value type is a boolean or a string.

Interpolation for simple number and coordinate types will always succeed, as will any type
that implements [`StableInterpolate`]. Types which have different variants such as
[`Val`] and [`Color`] will only fail if the units are different.
Note that [`Color`] has its own, non-fallible mixing methods, but those entail
automatically converting between different color spaces, and is both expensive and complex.
[`TryStableInterpolate`] is more conservative, and doesn't automatically convert between
color spaces. This produces a color interpolation that has more predictable performance.

[`Val::Px`]: https://docs.rs/bevy/latest/bevy/ui/enum.Val.html#variant.Px
[`Val::Percent`]: https://docs.rs/bevy/latest/bevy/ui/enum.Val.html#variant.Percent
[`Val`]: https://docs.rs/bevy/latest/bevy/ui/enum.Val.html
[`Color`]: https://docs.rs/bevy/latest/bevy/color/enum.Color.html

**Methods:**

- `Error`: Error produced when the value cannot be interpolated.
- `try_interpolate_stable`: Attempt to interpolate the value. This may fail if the two interpolation values have
- `try_interpolate_stable_assign`: A version of [`try_interpolate_stable`] that assigns the result to `self` for convenience.
- `try_smooth_nudge`: Like [`StableInterpolate::smooth_nudge`] but fallible.



## bevy_math::common_traits::VecInterpolateError

*Enum*

Errors produced when interpolating dynamically-sized arrays

**Generic Parameters:**
- E

**Variants:**
- `MismatchedLength` - Produced when arrays to be interpolated are of different lengths
- `Inner(E)` - Produced when an error occurs interpolating an array element

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_math::common_traits::VectorSpace

*Trait*

A type that supports the mathematical operations of a real vector space, irrespective of dimension.
In particular, this means that the implementing type supports:
- Scalar multiplication and division on the right by elements of `Self::Scalar`
- Negation
- Addition and subtraction
- Zero

Within the limitations of floating point arithmetic, all the following are required to hold:
- (Associativity of addition) For all `u, v, w: Self`, `(u + v) + w == u + (v + w)`.
- (Commutativity of addition) For all `u, v: Self`, `u + v == v + u`.
- (Additive identity) For all `v: Self`, `v + Self::ZERO == v`.
- (Additive inverse) For all `v: Self`, `v - v == v + (-v) == Self::ZERO`.
- (Compatibility of multiplication) For all `a, b: Self::Scalar`, `v: Self`, `v * (a * b) == (v * a) * b`.
- (Multiplicative identity) For all `v: Self`, `v * 1.0 == v`.
- (Distributivity for vector addition) For all `a: Self::Scalar`, `u, v: Self`, `(u + v) * a == u * a + v * a`.
- (Distributivity for scalar addition) For all `a, b: Self::Scalar`, `v: Self`, `v * (a + b) == v * a + v * b`.

Note that, because implementing types use floating point arithmetic, they are not required to actually
implement `PartialEq` or `Eq`.

**Methods:**

- `Scalar`: The scalar type of this vector space.
- `ZERO`: The zero vector, which is the identity of addition for the vector space type.
- `lerp`: Perform vector space linear interpolation between this element and another, based



## bevy_math::common_traits::WithDerivative

*Struct*

A value with its derivative.

**Generic Parameters:**
- T

**Fields:**
- `value: T` - The underlying value.
- `derivative: <T as >::Tangent` - The derivative at `value`.

**Traits:** Copy

**Trait Implementations:**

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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_math::common_traits::WithTwoDerivatives

*Struct*

A value together with its first and second derivatives.

**Generic Parameters:**
- T

**Fields:**
- `value: T` - The underlying value.
- `derivative: <T as >::Tangent` - The derivative at `value`.
- `second_derivative: <<T as >::Tangent as HasTangent>::Tangent` - The second derivative at `value`.

**Traits:** Copy

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



