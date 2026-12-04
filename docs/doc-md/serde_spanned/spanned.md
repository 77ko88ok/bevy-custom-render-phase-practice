**serde_spanned > spanned**

# Module: spanned

## Contents

**Structs**

- [`Spanned`](#spanned) - A spanned value, indicating the range at which it is defined in the source.

---

## serde_spanned::spanned::Spanned

*Struct*

A spanned value, indicating the range at which it is defined in the source.

**Generic Parameters:**
- T

**Methods:**

- `fn new(range: core::ops::Range<usize>, value: T) -> Self` - Create a spanned value encompassing the given byte range.
- `fn span(self: &Self) -> core::ops::Range<usize>` - Byte range
- `fn into_inner(self: Self) -> T` - Consumes the spanned value and returns the contained value.
- `fn get_ref(self: &Self) -> &T` - Returns a reference to the contained value.
- `fn get_mut(self: & mut Self) -> & mut T` - Returns a mutable reference to the contained value.

**Traits:** Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Borrow**
  - `fn borrow(self: &Self) -> &str`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Borrow**
  - `fn borrow(self: &Self) -> &str`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



