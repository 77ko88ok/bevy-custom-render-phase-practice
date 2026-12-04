**bevy_reflect > path > error**

# Module: path::error

## Contents

**Structs**

- [`AccessError`](#accesserror) - An error originating from an [`Access`] of an element within a type.

**Enums**

- [`AccessErrorKind`](#accesserrorkind) - The kind of [`AccessError`], along with some kind-specific information.

---

## bevy_reflect::path::error::AccessError

*Struct*

An error originating from an [`Access`] of an element within a type.

Use the `Display` impl of this type to get information on the error.

Some sample messages:

```text
Error accessing element with `.alpha` access (offset 14): The struct accessed doesn't have an "alpha" field
Error accessing element with '[0]' access: Expected index access to access a list, found a struct instead.
Error accessing element with '.4' access: Expected variant index access to access a Tuple variant, found a Unit variant instead.
```

**Generic Parameters:**
- 'a

**Methods:**

- `fn kind(self: &Self) -> &AccessErrorKind` - Returns the kind of [`AccessError`].
- `fn access(self: &Self) -> &Access` - The returns the [`Access`] that this [`AccessError`] occurred in.
- `fn offset(self: &Self) -> Option<&usize>` - If the [`Access`] was created with a parser or an offset was manually provided,

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_reflect::path::error::AccessErrorKind

*Enum*

The kind of [`AccessError`], along with some kind-specific information.

**Variants:**
- `MissingField(crate::ReflectKind)` - An error that occurs when a certain type doesn't
- `IncompatibleTypes{ expected: crate::ReflectKind, actual: crate::ReflectKind }` - An error that occurs when using an [`Access`] on the wrong type.
- `IncompatibleEnumVariantTypes{ expected: crate::enums::VariantType, actual: crate::enums::VariantType }` - An error that occurs when using an [`Access`] on the wrong enum variant.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



