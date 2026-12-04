**icu_locale_core > extensions > unicode > keywords**

# Module: extensions::unicode::keywords

## Contents

**Structs**

- [`Keywords`](#keywords) - A list of [`Key`]-[`Value`] pairs representing functional information

---

## icu_locale_core::extensions::unicode::keywords::Keywords

*Struct*

A list of [`Key`]-[`Value`] pairs representing functional information
about locale's internationalization preferences.

Here are examples of fields used in Unicode:
- `hc` - Hour Cycle (`h11`, `h12`, `h23`, `h24`)
- `ca` - Calendar (`buddhist`, `gregory`, ...)
- `fw` - First Day Of the Week (`sun`, `mon`, `sat`, ...)

You can find the full list in [`Unicode BCP 47 U Extension`] section of LDML.

[`Unicode BCP 47 U Extension`]: https://unicode.org/reports/tr35/tr35.html#Key_And_Type_Definitions_

# Examples

Manually build up a [`Keywords`] object:

```
use icu::locale::extensions::unicode::{Keywords, key, value};

let keywords = [(key!("hc"), value!("h23"))]
    .into_iter()
    .collect::<Keywords>();

assert_eq!(&keywords.to_string(), "hc-h23");
```

Access a [`Keywords`] object from a [`Locale`]:

```
use icu::locale::{
    Locale,
    extensions::unicode::{key, value},
};

let loc: Locale = "und-u-hc-h23-kc-true".parse().expect("Valid BCP-47");

assert_eq!(loc.extensions.unicode.keywords.get(&key!("ca")), None);
assert_eq!(
    loc.extensions.unicode.keywords.get(&key!("hc")),
    Some(&value!("h23"))
);
assert_eq!(
    loc.extensions.unicode.keywords.get(&key!("kc")),
    Some(&value!("true"))
);

assert_eq!(loc.extensions.unicode.keywords.to_string(), "hc-h23-kc");
```

[`Locale`]: crate::Locale

**Tuple Struct**: `()`

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new() -> Self` - Returns a new empty list of key-value pairs. Same as [`default()`](Default::default()), but is `const`.
- `fn new_single(key: Key, value: Value) -> Self` - Create a new list of key-value pairs having exactly one pair, callable in a `const` context.
- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which takes a str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no keywords.
- `fn contains_key<Q>(self: &Self, key: &Q) -> bool` - Returns `true` if the list contains a [`Value`] for the specified [`Key`].
- `fn get<Q>(self: &Self, key: &Q) -> Option<&Value>` - Returns a reference to the [`Value`] corresponding to the [`Key`].
- `fn get_mut<Q>(self: & mut Self, key: &Q) -> Option<& mut Value>` - Returns a mutable reference to the [`Value`] corresponding to the [`Key`].
- `fn set(self: & mut Self, key: Key, value: Value) -> Option<Value>` - Sets the specified keyword, returning the old value if it already existed.
- `fn remove<Q>(self: & mut Self, key: Q) -> Option<Value>` - Removes the specified keyword, returning the old value if it existed.
- `fn clear(self: & mut Self) -> Self` - Clears all Unicode extension keywords, leaving Unicode attributes.
- `fn retain_by_key<F>(self: & mut Self, predicate: F)` - Retains a subset of keywords as specified by the predicate function.
- `fn strict_cmp(self: &Self, other: &[u8]) -> Ordering` - Compare this [`Keywords`] with BCP-47 bytes.
- `fn iter(self: &Self) -> impl Trait` - Produce an ordered iterator over key-value pairs
- `fn extend_from_keywords(self: & mut Self, other: Keywords)` - Extends the `Keywords` with values from  another `Keywords`.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
- **From**
  - `fn from(map: LiteMap<Key, Value, ShortBoxSlice<(Key, Value)>>) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



