**bevy_reflect > fields**

# Module: fields

## Contents

**Structs**

- [`NamedField`](#namedfield) - The named field of a reflected struct.
- [`UnnamedField`](#unnamedfield) - The unnamed field of a reflected tuple or tuple struct.

**Enums**

- [`FieldId`](#fieldid) - A representation of a field's accessor.

---

## bevy_reflect::fields::FieldId

*Enum*

A representation of a field's accessor.

**Variants:**
- `Named(alloc::borrow::Cow<'static, str>)` - Access a field by name.
- `Unnamed(usize)` - Access a field by index.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::fields::NamedField

*Struct*

The named field of a reflected struct.

**Methods:**

- `fn new<T>(name: &'static str) -> Self` - Create a new [`NamedField`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this field.
- `fn name(self: &Self) -> &'static str` - The name of the field.
- `fn type_info(self: &Self) -> Option<&'static TypeInfo>` - The [`TypeInfo`] of the field.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this item.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this item has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::fields::UnnamedField

*Struct*

The unnamed field of a reflected tuple or tuple struct.

**Methods:**

- `fn new<T>(index: usize) -> Self` - Create a new [`UnnamedField`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this field.
- `fn index(self: &Self) -> usize` - Returns the index of the field.
- `fn type_info(self: &Self) -> Option<&'static TypeInfo>` - The [`TypeInfo`] of the field.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this item.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this item has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



