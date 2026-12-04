**icu_locale_core > extensions > transform > fields**

# Module: extensions::transform::fields

## Contents

**Structs**

- [`Fields`](#fields) - A list of [`Key`]-[`Value`] pairs representing functional information

---

## icu_locale_core::extensions::transform::fields::Fields

*Struct*

A list of [`Key`]-[`Value`] pairs representing functional information
about content transformations.

Here are examples of fields used in Unicode:
- `s0`, `d0` - Transform source/destination
- `t0` - Machine Translation
- `h0` - Hybrid Locale Identifiers

You can find the full list in [`Unicode BCP 47 T Extension`] section of LDML.

[`Unicode BCP 47 T Extension`]: https://unicode.org/reports/tr35/tr35.html#BCP47_T_Extension

# Examples

```
use icu::locale::extensions::transform::{Fields, Value, key};

let value = "hybrid".parse::<Value>().expect("Failed to parse a Value.");
let fields = [(key!("h0"), value)].into_iter().collect::<Fields>();

assert_eq!(&fields.to_string(), "h0-hybrid");
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new() -> Self` - Returns a new empty list of key-value pairs. Same as [`default()`](Default::default()), but is `const`.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no fields.
- `fn clear(self: & mut Self) -> Self` - Empties the [`Fields`] list.
- `fn contains_key<Q>(self: &Self, key: &Q) -> bool` - Returns `true` if the list contains a [`Value`] for the specified [`Key`].
- `fn get<Q>(self: &Self, key: &Q) -> Option<&Value>` - Returns a reference to the [`Value`] corresponding to the [`Key`].
- `fn set(self: & mut Self, key: Key, value: Value) -> Option<Value>` - Sets the specified keyword, returning the old value if it already existed.
- `fn retain_by_key<F>(self: & mut Self, predicate: F)` - Retains a subset of fields as specified by the predicate function.

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(map: LiteMap<Key, Value>) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



