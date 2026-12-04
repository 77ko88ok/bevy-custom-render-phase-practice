**bevy_ecs > change_detection > maybe_location**

# Module: change_detection::maybe_location

## Contents

**Structs**

- [`MaybeLocation`](#maybelocation) - A value that contains a `T` if the `track_location` feature is enabled,

---

## bevy_ecs::change_detection::maybe_location::MaybeLocation

*Struct*

A value that contains a `T` if the `track_location` feature is enabled,
and is a ZST if it is not.

The overall API is similar to [`Option`], but whether the value is `Some` or `None` is set at compile
time and is the same for all values.

If the `track_location` feature is disabled, then all functions on this type that return
an `MaybeLocation` will have an empty body and should be removed by the optimizer.

This allows code to be written that will be checked by the compiler even when the feature is disabled,
but that will be entirely removed during compilation.

**Generic Parameters:**
- T

**Methods:**

- `fn new(_value: T) -> Self` - Constructs a new `MaybeLocation` that wraps the given value.
- `fn new_with<impl FnOnce() -> T>(_f: impl Trait) -> Self` - Constructs a new `MaybeLocation` that wraps the result of the given closure.
- `fn map<U, impl FnOnce(T) -> U>(self: Self, _f: impl Trait) -> MaybeLocation<U>` - Maps an `MaybeLocation<T> `to `MaybeLocation<U>` by applying a function to a contained value.
- `fn zip<U>(self: Self, _other: MaybeLocation<U>) -> MaybeLocation<(T, U)>` - Converts a pair of `MaybeLocation` values to an `MaybeLocation` of a tuple.
- `fn unwrap_or_default(self: Self) -> T` - Returns the contained value or a default.
- `fn into_option(self: Self) -> Option<T>` - Converts an `MaybeLocation` to an [`Option`] to allow run-time branching.
- `fn new_with_flattened<impl FnOnce() -> Option<MaybeLocation<T>>>(_f: impl Trait) -> Self` - Constructs a new `MaybeLocation` that wraps the result of the given closure.
- `fn transpose(self: Self) -> Option<MaybeLocation<T>>` - Transposes a `MaybeLocation` of an [`Option`] into an [`Option`] of a `MaybeLocation`.
- `fn as_ref(self: &Self) -> MaybeLocation<&T>` - Converts from `&MaybeLocation<T>` to `MaybeLocation<&T>`.
- `fn as_mut(self: & mut Self) -> MaybeLocation<& mut T>` - Converts from `&mut MaybeLocation<T>` to `MaybeLocation<&mut T>`.
- `fn as_deref(self: &Self) -> MaybeLocation<&<T as >::Target>` - Converts from `&MaybeLocation<T>` to `MaybeLocation<&T::Target>`.
- `fn as_deref_mut(self: & mut Self) -> MaybeLocation<& mut <T as >::Target>` - Converts from `&mut MaybeLocation<T>` to `MaybeLocation<&mut T::Target>`.
- `fn copied(self: &Self) -> MaybeLocation<T>` - Maps an `MaybeLocation<&T>` to an `MaybeLocation<T>` by copying the contents.
- `fn copied(self: &Self) -> MaybeLocation<T>` - Maps an `MaybeLocation<&mut T>` to an `MaybeLocation<T>` by copying the contents.
- `fn assign(self: & mut Self, _value: MaybeLocation<T>)` - Assigns the contents of an `MaybeLocation<T>` to an `MaybeLocation<&mut T>`.
- `fn caller() -> Self` - Returns the source location of the caller of this function. If that function's caller is

**Traits:** Copy, Eq

**Trait Implementations:**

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
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, _f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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



