**naga > valid > compose**

# Module: valid::compose

## Contents

**Enums**

- [`ComposeError`](#composeerror)

---

## naga::valid::compose::ComposeError

*Enum*

**Variants:**
- `Type(crate::arena::Handle<crate::Type>)`
- `ComponentCount{ given: u32, expected: u32 }`
- `ComponentType{ index: u32 }`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



