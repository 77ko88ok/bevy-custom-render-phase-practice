**writeable > adapters**

# Module: adapters

## Contents

**Structs**

- [`LossyWrap`](#lossywrap) - A lossy wrapper for a [`TryWriteable`] that implements [`Writeable`]

---

## writeable::adapters::LossyWrap

*Struct*

A lossy wrapper for a [`TryWriteable`] that implements [`Writeable`]
and ignores any errors.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> Cow<str>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



