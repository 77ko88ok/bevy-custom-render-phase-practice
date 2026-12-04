**icu_locale_core > extensions**

# Module: extensions

## Contents

**Modules**

- [`other`](#other) - Other Use Extensions is a list of extensions other than unicode,
- [`private`](#private) - Private Use Extensions is a list of extensions intended for
- [`transform`](#transform) - Transform Extensions provide information on content transformations in a given locale.
- [`unicode`](#unicode) - Unicode Extensions provide information about user preferences in a given locale.

**Structs**

- [`Extensions`](#extensions) - A map of extensions associated with a given [`Locale`](crate::Locale).

**Enums**

- [`ExtensionType`](#extensiontype) - Defines the type of extension.

---

## icu_locale_core::extensions::ExtensionType

*Enum*

Defines the type of extension.

**Variants:**
- `Transform` - Transform Extension Type marked as `t`.
- `Unicode` - Unicode Extension Type marked as `u`.
- `Private` - Private Extension Type marked as `x`.
- `Other(u8)` - All other extension types.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## icu_locale_core::extensions::Extensions

*Struct*

A map of extensions associated with a given [`Locale`](crate::Locale).

**Fields:**
- `unicode: unicode::Unicode` - A representation of the data for a Unicode extension, when present in the locale identifier.
- `transform: transform::Transform` - A representation of the data for a transform extension, when present in the locale identifier.
- `private: private::Private` - A representation of the data for a private-use extension, when present in the locale identifier.
- `other: alloc::vec::Vec<other::Other>` - A sequence of any other extensions that are present in the locale identifier but are not formally

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.
- `fn new() -> Self` - Returns a new empty map of extensions. Same as [`default()`](Default::default()), but is `const`.
- `fn from_unicode(unicode: Unicode) -> Self` - Function to create a new map of extensions containing exactly one unicode extension, callable in `const`
- `fn is_empty(self: &Self) -> bool` - Returns whether there are no extensions present.
- `fn total_cmp(self: &Self, other: &Self) -> Ordering` - Returns an ordering suitable for use in [`BTreeSet`].
- `fn retain_by_type<F>(self: & mut Self, predicate: F)` - Retains the specified extension types, clearing all others.

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: other

Other Use Extensions is a list of extensions other than unicode,
transform or private.

Those extensions are treated as a pass-through, and no Unicode related
behavior depends on them.

The main struct for this extension is [`Other`] which is a list of [`Subtag`]s.

# Examples

```
use icu::locale::Locale;
use icu::locale::extensions::other::Other;

let mut loc: Locale = "en-US-a-foo-faa".parse().expect("Parsing failed.");
```



## Module: private

Private Use Extensions is a list of extensions intended for
private use.

Those extensions are treated as a pass-through, and no Unicode related
behavior depends on them.

The main struct for this extension is [`Private`] which is a list of [`Subtag`]s.

# Examples

```
use icu::locale::extensions::private::subtag;
use icu::locale::{Locale, locale};

let mut loc: Locale = "en-US-x-foo-faa".parse().expect("Parsing failed.");

assert!(loc.extensions.private.contains(&subtag!("foo")));
assert_eq!(loc.extensions.private.iter().next(), Some(&subtag!("foo")));

loc.extensions.private.clear();

assert!(loc.extensions.private.is_empty());
assert_eq!(loc, locale!("en-US"));
```



## Module: transform

Transform Extensions provide information on content transformations in a given locale.

The main struct for this extension is [`Transform`] which contains [`Fields`] and an
optional [`LanguageIdentifier`].

[`LanguageIdentifier`]: super::super::LanguageIdentifier

# Examples

```
use icu::locale::extensions::transform::{Fields, Key, Transform, Value};
use icu::locale::{LanguageIdentifier, Locale};

let mut loc: Locale =
    "en-US-t-es-ar-h0-hybrid".parse().expect("Parsing failed.");

let lang: LanguageIdentifier =
    "es-AR".parse().expect("Parsing LanguageIdentifier failed.");

let key: Key = "h0".parse().expect("Parsing key failed.");
let value: Value = "hybrid".parse().expect("Parsing value failed.");

assert_eq!(loc.extensions.transform.lang, Some(lang));
assert!(loc.extensions.transform.fields.contains_key(&key));
assert_eq!(loc.extensions.transform.fields.get(&key), Some(&value));

assert_eq!(&loc.extensions.transform.to_string(), "t-es-ar-h0-hybrid");
```



## Module: unicode

Unicode Extensions provide information about user preferences in a given locale.

The main struct for this extension is [`Unicode`] which contains [`Keywords`] and
[`Attributes`].


# Examples

```
use icu::locale::Locale;
use icu::locale::extensions::unicode::{Unicode, attribute, key, value};

let loc: Locale = "en-US-u-foobar-hc-h12".parse().expect("Parsing failed.");

assert_eq!(
    loc.extensions.unicode.keywords.get(&key!("hc")),
    Some(&value!("h12"))
);
assert!(
    loc.extensions
        .unicode
        .attributes
        .contains(&attribute!("foobar"))
);
```



