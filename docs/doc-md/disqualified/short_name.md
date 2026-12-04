**disqualified > short_name**

# Module: short_name

## Contents

**Structs**

- [`ShortName`](#shortname) - Lazily shortens a type name to remove all module paths.

---

## disqualified::short_name::ShortName

*Struct*

Lazily shortens a type name to remove all module paths.

The short name of a type is its full name as returned by
[`core::any::type_name`], but with the prefix of all paths removed. For
example, the short name of `alloc::vec::Vec<core::option::Option<u32>>`
would be `Vec<Option<u32>>`.

Shortening is performed lazily without allocation.
 To get a [`String`] from this type, use the [`to_string`](`alloc::string::ToString::to_string`) method.

# Examples

```rust
# use disqualified::ShortName;
#
# mod foo {
#     pub mod bar {
#         pub struct Baz;
#     }
# }
let short_name = ShortName::of::<foo::bar::Baz>(); // Baz
```

**Generic Parameters:**
- 'a

**Tuple Struct**: `(&'a str)`

**Methods:**

- `fn of<T>() -> Self` - Gets a shortened version of the name of the type `T`.
- `fn original(self: &Self) -> &'a str` - Gets the original name before shortening.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(value: &'a str) -> Self`



