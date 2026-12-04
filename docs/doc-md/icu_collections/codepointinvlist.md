**icu_collections > codepointinvlist**

# Module: codepointinvlist

## Contents

**Structs**

- [`InvalidSetError`](#invalidseterror) - A [`CodePointInversionList`] was constructed with an invalid inversion list
- [`RangeError`](#rangeerror) - A [`CodePointInversionList`] was constructed from an invalid range

---

## icu_collections::codepointinvlist::InvalidSetError

*Struct*

A [`CodePointInversionList`] was constructed with an invalid inversion list

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## icu_collections::codepointinvlist::RangeError

*Struct*

A [`CodePointInversionList`] was constructed from an invalid range

**Tuple Struct**: `(u32, u32)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



