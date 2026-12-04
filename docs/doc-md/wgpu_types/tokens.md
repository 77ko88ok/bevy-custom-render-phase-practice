**wgpu_types > tokens**

# Module: tokens

## Contents

**Structs**

- [`ExperimentalFeatures`](#experimentalfeatures) - Token of the user agreeing to access experimental features.
- [`LoadOpDontCare`](#loadopdontcare) - Token of the user agreeing to use [`LoadOp::DontCare`](crate::LoadOp::DontCare).

---

## wgpu_types::tokens::ExperimentalFeatures

*Struct*

Token of the user agreeing to access experimental features.

**Methods:**

- `fn disabled() -> Self` - Uses of [`Features`] prefixed with "EXPERIMENTAL" are disallowed.
- `fn enabled() -> Self` - Uses of [`Features`] prefixed with "EXPERIMENTAL" may result
- `fn is_enabled(self: &Self) -> bool` - Returns true if the user has agreed to access experimental features.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::tokens::LoadOpDontCare

*Struct*

Token of the user agreeing to use [`LoadOp::DontCare`](crate::LoadOp::DontCare).

**Methods:**

- `fn enabled() -> Self` - Using [`LoadOp::DontCare`](crate::LoadOp::DontCare) will result

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



