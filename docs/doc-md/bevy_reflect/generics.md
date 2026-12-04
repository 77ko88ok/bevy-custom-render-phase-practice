**bevy_reflect > generics**

# Module: generics

## Contents

**Structs**

- [`ConstParamInfo`](#constparaminfo) - Type information for a const generic parameter.
- [`Generics`](#generics) - The generic parameters of a type.
- [`TypeParamInfo`](#typeparaminfo) - Type information for a generic type parameter.

**Enums**

- [`GenericInfo`](#genericinfo) - An enum representing a generic parameter.

---

## bevy_reflect::generics::ConstParamInfo

*Struct*

Type information for a const generic parameter.

An example of a const parameter would be `N` in `struct Foo<const N: usize>`.

**Methods:**

- `fn new<T, impl Into<Cow<'static, str>>>(name: impl Trait) -> Self` - Creates a new const parameter with the given name.
- `fn with_default<T>(self: Self, default: T) -> Self` - Sets the default value for the parameter.
- `fn name(self: &Self) -> &Cow<'static, str>` - The name of the const parameter.
- `fn default(self: &Self) -> Option<&dyn Reflect>` - The default value for the parameter, if any.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::generics::GenericInfo

*Enum*

An enum representing a generic parameter.

**Variants:**
- `Type(TypeParamInfo)` - A type parameter.
- `Const(ConstParamInfo)` - A const parameter.

**Methods:**

- `fn name(self: &Self) -> &Cow<'static, str>` - The name of the generic parameter.
- `fn is_const(self: &Self) -> bool` - Whether the generic parameter is a const parameter.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.

**Trait Implementations:**

- **From**
  - `fn from(value: TypeParamInfo) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: ConstParamInfo) -> Self`



## bevy_reflect::generics::Generics

*Struct*

The generic parameters of a type.

This is automatically generated via the [`Reflect` derive macro]
and stored on the [`TypeInfo`] returned by [`Typed::type_info`]
for types that have generics.

It supports both type parameters and const parameters
so long as they implement [`TypePath`].

If the type has no generics, this will be empty.

If the type is marked with `#[reflect(type_path = false)]`,
the generics will be empty even if the type has generics.

[`Reflect` derive macro]: bevy_reflect_derive::Reflect
[`TypeInfo`]: crate::info::TypeInfo
[`Typed::type_info`]: crate::Typed::type_info

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates an empty set of generics.
- `fn get_named(self: &Self, name: &str) -> Option<&GenericInfo>` - Finds the generic parameter with the given name.
- `fn with<impl Into<GenericInfo>>(self: Self, info: impl Trait) -> Self` - Adds the given generic parameter to the set.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_reflect::generics::TypeParamInfo

*Struct*

Type information for a generic type parameter.

An example of a type parameter would be `T` in `struct Foo<T>`.

**Methods:**

- `fn new<T, impl Into<Cow<'static, str>>>(name: impl Trait) -> Self` - Creates a new type parameter with the given name.
- `fn with_default<T>(self: Self) -> Self` - Sets the default type for the parameter.
- `fn name(self: &Self) -> &Cow<'static, str>` - The name of the type parameter.
- `fn default(self: &Self) -> Option<&Type>` - The default type for the parameter, if any.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



