**wgpu_core > error**

# Module: error

## Contents

**Structs**

- [`ContextError`](#contexterror)
- [`MultiError`](#multierror) - Don't use this error type with thiserror's #[error(transparent)]

**Type Aliases**

- [`ContextErrorSource`](#contexterrorsource)

---

## wgpu_core::error::ContextError

*Struct*

**Fields:**
- `fn_ident: &'static str`
- `source: ContextErrorSource`
- `label: alloc::string::String`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_core::error::ContextErrorSource

*Type Alias*: `alloc::boxed::Box<dyn Error>`



## wgpu_core::error::MultiError

*Struct*

Don't use this error type with thiserror's #[error(transparent)]

**Methods:**

- `fn new<T, impl ExactSizeIterator<Item = T>>(iter: impl Trait) -> Option<Self>`
- `fn errors(self: &Self) -> Box<dyn Iterator>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`



