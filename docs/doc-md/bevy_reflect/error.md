**bevy_reflect > error**

# Module: error

## Contents

**Enums**

- [`ReflectCloneError`](#reflectcloneerror) - An error that occurs when cloning a type via [`PartialReflect::reflect_clone`].

---

## bevy_reflect::error::ReflectCloneError

*Enum*

An error that occurs when cloning a type via [`PartialReflect::reflect_clone`].

[`PartialReflect::reflect_clone`]: crate::PartialReflect::reflect_clone

**Variants:**
- `NotImplemented{ type_path: alloc::borrow::Cow<'static, str> }` - The type does not have a custom implementation for [`PartialReflect::reflect_clone`].
- `NotCloneable{ type_path: alloc::borrow::Cow<'static, str> }` - The type cannot be cloned via [`PartialReflect::reflect_clone`].
- `FieldNotCloneable{ field: crate::FieldId, variant: Option<alloc::borrow::Cow<'static, str>>, container_type_path: alloc::borrow::Cow<'static, str> }` - The field cannot be cloned via [`PartialReflect::reflect_clone`].
- `FailedDowncast{ expected: alloc::borrow::Cow<'static, str>, received: alloc::borrow::Cow<'static, str> }` - Could not downcast to the expected type.

**Traits:** Error, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



