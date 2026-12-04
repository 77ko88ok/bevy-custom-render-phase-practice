**bevy_reflect > reflect**

# Module: reflect

## Contents

**Enums**

- [`ApplyError`](#applyerror) - A enumeration of all error outcomes that might happen when running [`try_apply`](PartialReflect::try_apply).

**Traits**

- [`PartialReflect`](#partialreflect) - The foundational trait of [`bevy_reflect`], used for accessing and modifying data dynamically.
- [`Reflect`](#reflect) - A core trait of [`bevy_reflect`], used for downcasting to concrete types.

---

## bevy_reflect::reflect::ApplyError

*Enum*

A enumeration of all error outcomes that might happen when running [`try_apply`](PartialReflect::try_apply).

**Variants:**
- `MismatchedKinds{ from_kind: crate::ReflectKind, to_kind: crate::ReflectKind }` - Attempted to apply the wrong [kind](ReflectKind) to a type, e.g. a struct to an enum.
- `MissingEnumField{ variant_name: alloc::boxed::Box<str>, field_name: alloc::boxed::Box<str> }` - Enum variant that we tried to apply to was missing a field.
- `MismatchedTypes{ from_type: alloc::boxed::Box<str>, to_type: alloc::boxed::Box<str> }` - Tried to apply incompatible types.
- `DifferentSize{ from_size: usize, to_size: usize }` - Attempted to apply an [array-like] type to another of different size, e.g. a [u8; 4] to [u8; 3].
- `UnknownVariant{ enum_name: alloc::boxed::Box<str>, variant_name: alloc::boxed::Box<str> }` - The enum we tried to apply to didn't contain a variant with the give name.
- `CloneError(crate::ReflectCloneError)` - A value could not be converted to its dynamic representation via

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: ReflectCloneError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(value: ReflectKindMismatchError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## bevy_reflect::reflect::PartialReflect

*Trait*

The foundational trait of [`bevy_reflect`], used for accessing and modifying data dynamically.

This is a supertrait of [`Reflect`],
meaning any type which implements `Reflect` implements `PartialReflect` by definition.

It's recommended to use [the derive macro for `Reflect`] rather than manually implementing this trait.
Doing so will automatically implement this trait as well as many other useful traits for reflection,
including one of the appropriate subtraits: [`Struct`], [`TupleStruct`] or [`Enum`].

See the [crate-level documentation] to see how this trait and its subtraits can be used.

[`bevy_reflect`]: crate
[the derive macro for `Reflect`]: bevy_reflect_derive::Reflect
[`Struct`]: crate::structs::Struct
[`TupleStruct`]: crate::tuple_struct::TupleStruct
[`Enum`]: crate::enums::Enum
[crate-level documentation]: crate

**Methods:**

- `get_represented_type_info`: Returns the [`TypeInfo`] of the type _represented_ by this value.
- `into_partial_reflect`: Casts this type to a boxed, reflected value.
- `as_partial_reflect`: Casts this type to a reflected value.
- `as_partial_reflect_mut`: Casts this type to a mutable, reflected value.
- `try_into_reflect`: Attempts to cast this type to a boxed, [fully-reflected] value.
- `try_as_reflect`: Attempts to cast this type to a [fully-reflected] value.
- `try_as_reflect_mut`: Attempts to cast this type to a mutable, [fully-reflected] value.
- `apply`: Applies a reflected value to this value.
- `try_apply`: Tries to [`apply`](PartialReflect::apply) a reflected value to this value.
- `reflect_kind`: Returns a zero-sized enumeration of "kinds" of type.
- `reflect_ref`: Returns an immutable enumeration of "kinds" of type.
- `reflect_mut`: Returns a mutable enumeration of "kinds" of type.
- `reflect_owned`: Returns an owned enumeration of "kinds" of type.
- `to_dynamic`: Converts this reflected value into its dynamic representation based on its [kind].
- `reflect_clone`: Attempts to clone `Self` using reflection.
- `reflect_clone_and_take`: For a type implementing [`PartialReflect`], combines `reflect_clone` and
- `reflect_hash`: Returns a hash of the value (which includes the type).
- `reflect_partial_eq`: Returns a "partial equality" comparison result.
- `reflect_partial_cmp`: Returns a "partial comparison" result.
- `debug`: Debug formatter for the value.
- `is_dynamic`: Indicates whether or not this type is a _dynamic_ type.



## bevy_reflect::reflect::Reflect

*Trait*

A core trait of [`bevy_reflect`], used for downcasting to concrete types.

This is a subtrait of [`PartialReflect`],
meaning any type which implements `Reflect` implements `PartialReflect` by definition.

It's recommended to use [the derive macro] rather than manually implementing this trait.
Doing so will automatically implement this trait, [`PartialReflect`], and many other useful traits for reflection,
including one of the appropriate subtraits: [`Struct`], [`TupleStruct`] or [`Enum`].

If you need to use this trait as a generic bound along with other reflection traits,
for your convenience, consider using [`Reflectable`] instead.

See the [crate-level documentation] to see how this trait can be used.

[`bevy_reflect`]: crate
[the derive macro]: bevy_reflect_derive::Reflect
[`Struct`]: crate::structs::Struct
[`TupleStruct`]: crate::tuple_struct::TupleStruct
[`Enum`]: crate::enums::Enum
[`Reflectable`]: crate::Reflectable
[crate-level documentation]: crate

**Methods:**

- `into_any`: Returns the value as a [`Box<dyn Any>`][core::any::Any].
- `as_any`: Returns the value as a [`&dyn Any`][core::any::Any].
- `as_any_mut`: Returns the value as a [`&mut dyn Any`][core::any::Any].
- `into_reflect`: Casts this type to a boxed, fully-reflected value.
- `as_reflect`: Casts this type to a fully-reflected value.
- `as_reflect_mut`: Casts this type to a mutable, fully-reflected value.
- `set`: Performs a type-checked assignment of a reflected value to this value.



