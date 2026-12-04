**bevy_utils > debug_info**

# Module: debug_info

## Contents

**Structs**

- [`DebugName`](#debugname) - Wrapper to help debugging ECS issues. This is used to display the names of systems, components, ...

---

## bevy_utils::debug_info::DebugName

*Struct*

Wrapper to help debugging ECS issues. This is used to display the names of systems, components, ...

* If the `debug` feature is enabled, the actual name will be used
* If it is disabled, a string mentioning the disabled feature will be used

**Methods:**

- `fn borrowed(value: &'static str) -> Self` - Create a new `DebugName` from a `&str`
- `fn owned(value: String) -> Self` - Create a new `DebugName` from a `String`
- `fn type_name<T>() -> Self` - Create a new `DebugName` from a type by using its [`core::any::type_name`]
- `fn type_name_of_val<T>(_val: &T) -> Self` - Create a new `DebugName` from a type by using its [`core::any::type_name`]
- `fn shortname(self: &Self) -> ShortName` - Get the [`ShortName`] corresponding to this debug name

**Traits:** Eq

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &'static str) -> Self`
- **From**
  - `fn from(value: String) -> Self`
- **From**
  - `fn from(value: Cow<'static, str>) -> Self`



