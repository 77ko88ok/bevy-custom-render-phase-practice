**icu_provider > hello_world**

# Module: hello_world

## Contents

**Structs**

- [`FormattedHelloWorld`](#formattedhelloworld) - A formatted hello world message. Implements [`Writeable`].
- [`HelloWorld`](#helloworld) - A struct containing "Hello World" in the requested language.
- [`HelloWorldFormatter`](#helloworldformatter) - A type that formats localized "hello world" strings.
- [`HelloWorldFormatterPreferences`](#helloworldformatterpreferences) - Hello World Preferences.
- [`HelloWorldProvider`](#helloworldprovider) - A data provider returning Hello World strings in different languages.
- [`HelloWorldV1`](#helloworldv1) - Marker type for [`HelloWorld`].

---

## icu_provider::hello_world::FormattedHelloWorld

*Struct*

A formatted hello world message. Implements [`Writeable`].

For an example, see [`HelloWorldFormatter`].

**Generic Parameters:**
- 'l

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> $crate::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> $crate::_internal::Cow<str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::hello_world::HelloWorld

*Struct*

A struct containing "Hello World" in the requested language.

**Generic Parameters:**
- 'data

**Fields:**
- `message: alloc::borrow::Cow<'data, str>` - The translation of "Hello World".

**Traits:** MaybeAsVarULE

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ZeroFrom**
  - `fn zero_from(message: &'a str) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf HelloWorld<'zf_inner>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_provider::hello_world::HelloWorldFormatter

*Struct*

A type that formats localized "hello world" strings.

This type is intended to take the shape of a typical ICU4X formatter API.

# Examples

```
use icu_locale_core::locale;
use icu_provider::hello_world::{HelloWorldFormatter, HelloWorldProvider};
use writeable::assert_writeable_eq;

let fmt = HelloWorldFormatter::try_new_unstable(
    &HelloWorldProvider,
    locale!("eo").into(),
)
.expect("locale exists");

assert_writeable_eq!(fmt.format(), "Saluton, Mondo");
```

**Methods:**

- `fn try_new(prefs: HelloWorldFormatterPreferences) -> Result<Self, DataError>` - Creates a new [`HelloWorldFormatter`] for the specified locale.
- `fn try_new_unstable<P>(provider: &P, prefs: HelloWorldFormatterPreferences) -> Result<Self, DataError>` - A version of [`Self::try_new`] that uses custom data provided by a [`DataProvider`].
- `fn format<'l>(self: &'l Self) -> FormattedHelloWorld<'l>` - Formats a hello world message, returning a [`FormattedHelloWorld`].
- `fn format_to_string(self: &Self) -> String` - Formats a hello world message, returning a [`String`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::hello_world::HelloWorldFormatterPreferences

*Struct*

Hello World Preferences.

**Fields:**
- `locale_preferences: $crate::preferences::LocalePreferences` - Locale Preferences for the Preferences structure.

**Methods:**

- `fn extend(self: & mut Self, other: HelloWorldFormatterPreferences)` - Extends the preferences with the values from another set of preferences.
- `fn from_locale_strict(loc: &$crate::Locale) -> Result<Self, Self>` - Construct a `HelloWorldFormatterPreferences` from a `Locale`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(lid: $crate::LanguageIdentifier) -> Self`
- **From**
  - `fn from(loc: $crate::Locale) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(lid: &$crate::LanguageIdentifier) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(loc: &$crate::Locale) -> Self`



## icu_provider::hello_world::HelloWorldProvider

*Struct*

A data provider returning Hello World strings in different languages.

Mostly useful for testing.

# Examples

```
use icu_locale_core::data_locale;
use icu_provider::hello_world::*;
use icu_provider::prelude::*;

let german_hello_world: DataResponse<HelloWorldV1> = HelloWorldProvider
    .load(DataRequest {
        id: DataIdentifierBorrowed::for_locale(&data_locale!("de")),
        ..Default::default()
    })
    .expect("Loading should succeed");

assert_eq!("Hallo Welt", german_hello_world.payload.get().message);
```

Load the reverse string using an auxiliary key:

```
use icu_locale_core::data_locale;
use icu_provider::hello_world::*;
use icu_provider::prelude::*;

let reverse_hello_world: DataResponse<HelloWorldV1> = HelloWorldProvider
    .load(DataRequest {
        id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
            DataMarkerAttributes::from_str_or_panic("reverse"),
            &data_locale!("en"),
        ),
        ..Default::default()
    })
    .expect("Loading should succeed");

assert_eq!("Olleh Dlrow", reverse_hello_world.payload.get().message);
```

Load the nested string using an auxiliary key:

```
use icu_locale_core::data_locale;
use icu_provider::hello_world::*;
use icu_provider::prelude::*;

let nested_hello_world: DataResponse<HelloWorldV1> = HelloWorldProvider
    .load(DataRequest {
        id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
            DataMarkerAttributes::from_str_or_panic("nested/part"),
            &data_locale!("en"),
        ),
        ..Default::default()
    })
    .expect("Loading should succeed");

assert_eq!("Hello Nested", nested_hello_world.payload.get().message);
```

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IterableDataProvider**
  - `fn iter_ids(self: &Self) -> Result<BTreeSet<DataIdentifierCow>, DataError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **DryDataProvider**
  - `fn dry_load(self: &Self, req: DataRequest) -> Result<DataResponseMetadata, DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: DataRequest) -> Result<DataResponse<HelloWorldV1>, DataError>`
- **Default**
  - `fn default() -> Self`



## icu_provider::hello_world::HelloWorldV1

*Struct*

Marker type for [`HelloWorld`].

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



