**bevy_reflect > info > error**

# Module: info::error

## Contents

**Enums**

- [`TypeInfoError`](#typeinfoerror) - A [`TypeInfo`]-specific error.

---

## bevy_reflect::info::error::TypeInfoError

*Enum*

A [`TypeInfo`]-specific error.

[`TypeInfo`]: crate::info::TypeInfo

**Variants:**
- `KindMismatch{ expected: crate::ReflectKind, received: crate::ReflectKind }` - Caused when a type was expected to be of a certain [kind], but was not.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



