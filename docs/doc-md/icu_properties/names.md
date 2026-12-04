**icu_properties > names**

# Module: names

## Contents

**Structs**

- [`PropertyNamesLong`](#propertynameslong) - A struct capable of looking up a property name from a value
- [`PropertyNamesLongBorrowed`](#propertynameslongborrowed) - A borrowed wrapper around property value name-to-enum data, returned by
- [`PropertyNamesShort`](#propertynamesshort) - A struct capable of looking up a property name from a value
- [`PropertyNamesShortBorrowed`](#propertynamesshortborrowed) - A borrowed wrapper around property value name-to-enum data, returned by
- [`PropertyParser`](#propertyparser) - A struct capable of looking up a property value from a string name.
- [`PropertyParserBorrowed`](#propertyparserborrowed) - A borrowed wrapper around property value name-to-enum data, returned by

**Traits**

- [`NamedEnumeratedProperty`](#namedenumeratedproperty) - A property whose value names can be represented as strings.
- [`ParseableEnumeratedProperty`](#parseableenumeratedproperty) - A property whose value names can be parsed from strings.
- [`PropertyEnumToValueNameLookup`](#propertyenumtovaluenamelookup)

---

## icu_properties::names::NamedEnumeratedProperty

*Trait*

A property whose value names can be represented as strings.

**Methods:**

- `try_from_str`: Convenience method for `PropertyParser::new().get_loose(s)`
- `long_name`: Convenience method for `PropertyNamesLong::new().get(*self).unwrap()`
- `short_name`: Convenience method for `PropertyNamesShort::new().get(*self).unwrap()`



## icu_properties::names::ParseableEnumeratedProperty

*Trait*

A property whose value names can be parsed from strings.



## icu_properties::names::PropertyEnumToValueNameLookup

*Trait*

**Methods:**

- `get`



## icu_properties::names::PropertyNamesLong

*Struct*

A struct capable of looking up a property name from a value
Access its data by calling [`Self::as_borrowed()`] and using the methods on
[`PropertyNamesLongBorrowed`].

# Example

```
use icu::properties::PropertyNamesLong;
use icu::properties::props::CanonicalCombiningClass;

let names = PropertyNamesLong::<CanonicalCombiningClass>::new();
assert_eq!(
    names.get(CanonicalCombiningClass::KanaVoicing),
    Some("Kana_Voicing")
);
assert_eq!(
    names.get(CanonicalCombiningClass::AboveLeft),
    Some("Above_Left")
);
```

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> PropertyNamesLongBorrowed<'static, T>` - Creates a new instance of `PropertyNamesLongBorrowed<T>`.
- `fn try_new_unstable<impl DataProvider<T::DataMarkerLong> + ?Sized>(provider: &impl Trait) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> PropertyNamesLongBorrowed<T>` - Construct a borrowed version of this type that can be queried.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## icu_properties::names::PropertyNamesLongBorrowed

*Struct*

A borrowed wrapper around property value name-to-enum data, returned by
[`PropertyNamesLong::as_borrowed()`]. More efficient to query.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn get(self: Self, property: T) -> Option<&'a str>` - Get the property name given a value
- `fn new() -> Self` - Creates a new instance of `PropertyNamesLongBorrowed<T>`.
- `fn static_to_owned(self: Self) -> PropertyNamesLong<T>` - Cheaply converts a [`PropertyNamesLongBorrowed<'static>`] into a [`PropertyNamesLong`].

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## icu_properties::names::PropertyNamesShort

*Struct*

A struct capable of looking up a property name from a value
Access its data by calling [`Self::as_borrowed()`] and using the methods on
[`PropertyNamesShortBorrowed`].

# Example

```
use icu::properties::PropertyNamesShort;
use icu::properties::props::CanonicalCombiningClass;

let names = PropertyNamesShort::<CanonicalCombiningClass>::new();
assert_eq!(names.get(CanonicalCombiningClass::KanaVoicing), Some("KV"));
assert_eq!(names.get(CanonicalCombiningClass::AboveLeft), Some("AL"));
```

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> PropertyNamesShortBorrowed<'static, T>` - Creates a new instance of `PropertyNamesShortBorrowed<T>`.
- `fn try_new_unstable<impl DataProvider<T::DataMarkerShort> + ?Sized>(provider: &impl Trait) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> PropertyNamesShortBorrowed<T>` - Construct a borrowed version of this type that can be queried.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## icu_properties::names::PropertyNamesShortBorrowed

*Struct*

A borrowed wrapper around property value name-to-enum data, returned by
[`PropertyNamesShort::as_borrowed()`]. More efficient to query.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn get(self: Self, property: T) -> Option<&'a str>` - Get the property name given a value
- `fn get_locale_script(self: Self, property: Script) -> Option<icu_locale_core::subtags::Script>` - Gets the "name" of a script property as a `icu::locale::subtags::Script`.
- `fn new() -> Self` - Creates a new instance of `PropertyNamesShortBorrowed<T>`.
- `fn static_to_owned(self: Self) -> PropertyNamesShort<T>` - Cheaply converts a [`PropertyNamesShortBorrowed<'static>`] into a [`PropertyNamesShort`].

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## icu_properties::names::PropertyParser

*Struct*

A struct capable of looking up a property value from a string name.
Access its data by calling [`Self::as_borrowed()`] and using the methods on
[`PropertyParserBorrowed`].

The name can be a short name (`Lu`), a long name(`Uppercase_Letter`),
or an alias.

Property names can be looked up using "strict" matching (looking for a name
that matches exactly), or "loose matching", where the name is allowed to deviate
in terms of ASCII casing, whitespace, underscores, and hyphens.

# Example

```
use icu::properties::PropertyParser;
use icu::properties::props::GeneralCategory;

let lookup = PropertyParser::<GeneralCategory>::new();
// short name for value
assert_eq!(
    lookup.get_strict("Lu"),
    Some(GeneralCategory::UppercaseLetter)
);
assert_eq!(
    lookup.get_strict("Pd"),
    Some(GeneralCategory::DashPunctuation)
);
// long name for value
assert_eq!(
    lookup.get_strict("Uppercase_Letter"),
    Some(GeneralCategory::UppercaseLetter)
);
assert_eq!(
    lookup.get_strict("Dash_Punctuation"),
    Some(GeneralCategory::DashPunctuation)
);
// name has incorrect casing
assert_eq!(lookup.get_strict("dashpunctuation"), None);
// loose matching of name
assert_eq!(
    lookup.get_loose("dash-punctuation"),
    Some(GeneralCategory::DashPunctuation)
);
// fake property
assert_eq!(lookup.get_strict("Animated_Gif"), None);
```

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> PropertyParserBorrowed<'static, T>` - Creates a new instance of `PropertyParser<T>` using compiled data.
- `fn try_new_unstable<impl DataProvider<T::DataMarker> + ?Sized>(provider: &impl Trait) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> PropertyParserBorrowed<T>` - Construct a borrowed version of this type that can be queried.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::names::PropertyParserBorrowed

*Struct*

A borrowed wrapper around property value name-to-enum data, returned by
[`PropertyParser::as_borrowed()`]. More efficient to query.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn get_strict_u16(self: Self, name: &str) -> Option<u16>` - Get the property value as a u16, doing a strict search looking for
- `fn get_strict(self: Self, name: &str) -> Option<T>` - Get the property value as a `T`, doing a strict search looking for
- `fn get_loose_u16(self: Self, name: &str) -> Option<u16>` - Get the property value as a u16, doing a loose search looking for
- `fn get_loose(self: Self, name: &str) -> Option<T>` - Get the property value as a `T`, doing a loose search looking for
- `fn new() -> Self` - Creates a new instance of `PropertyParserBorrowed<T>` using compiled data.
- `fn static_to_owned(self: Self) -> PropertyParser<T>` - Cheaply converts a [`PropertyParserBorrowed<'static>`] into a [`PropertyParser`].

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



