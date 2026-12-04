**icu_locale_core > subtags > variants**

# Module: subtags::variants

## Contents

**Structs**

- [`Variants`](#variants) - A list of variants (examples: `["macos", "posix"]`, etc.)

---

## icu_locale_core::subtags::variants::Variants

*Struct*

A list of variants (examples: `["macos", "posix"]`, etc.)

[`Variants`] stores a list of [`Variant`] subtags in a canonical form
by sorting and deduplicating them.

# Examples

```
use icu::locale::subtags::{Variants, variant};

let mut v = vec![variant!("posix"), variant!("macos")];
v.sort();
v.dedup();

let variants: Variants = Variants::from_vec_unchecked(v);
assert_eq!(variants.to_string(), "macos-posix");
```

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Returns a new empty list of variants. Same as [`default()`](Default::default()), but is `const`.
- `fn from_variant(variant: Variant) -> Self` - Creates a new [`Variants`] set from a single [`Variant`].
- `fn from_vec_unchecked(input: Vec<Variant>) -> Self` - Creates a new [`Variants`] set from a [`Vec`].
- `fn clear(self: & mut Self) -> Self` - Empties the [`Variants`] list.
- `fn is_empty(self: &Self) -> bool` - Whether the list of variants is empty.
- `fn push(self: & mut Self, variant: Variant) -> bool` - Adds a variant to the list, maintaining sorted order.
- `fn remove(self: & mut Self, variant: &Variant) -> bool` - Removes a variant from the list.
- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.

**Traits:** Eq

**Trait Implementations:**

- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &[Variant]`



