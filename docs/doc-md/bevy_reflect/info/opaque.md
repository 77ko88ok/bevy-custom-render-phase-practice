**bevy_reflect > info > opaque**

# Module: info::opaque

## Contents

**Structs**

- [`OpaqueInfo`](#opaqueinfo) - A container for compile-time info related to reflection-opaque types, including primitives.

---

## bevy_reflect::info::opaque::OpaqueInfo

*Struct*

A container for compile-time info related to reflection-opaque types, including primitives.

This typically represents a type which cannot be broken down any further. This is often
due to technical reasons (or by definition), but it can also be a purposeful choice.

For example, [`i32`] cannot be broken down any further, so it is represented by an [`OpaqueInfo`].
And while [`String`] itself is a struct, its fields are private, so we don't really treat
it _as_ a struct. It therefore makes more sense to represent it as an [`OpaqueInfo`].

[`String`]: alloc::string::String

**Methods:**

- `fn new<T>() -> Self` - Creates a new [`OpaqueInfo`].
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



