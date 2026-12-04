**icu_provider > request**

# Module: request

## Contents

**Structs**

- [`AttributeParseError`](#attributeparseerror) - Invalid character
- [`DataIdentifierBorrowed`](#dataidentifierborrowed) - The borrowed version of a [`DataIdentifierCow`].
- [`DataIdentifierCow`](#dataidentifiercow) - A data identifier identifies a particular version of data, such as "English".
- [`DataMarkerAttributes`](#datamarkerattributes) - An additional key to identify data beyond a [`DataLocale`].
- [`DataRequest`](#datarequest) - The request type passed into all data provider implementations.
- [`DataRequestMetadata`](#datarequestmetadata) - Metadata for data requests. This is currently empty, but it may be extended with options

---

## icu_provider::request::AttributeParseError

*Struct*

Invalid character

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::request::DataIdentifierBorrowed

*Struct*

The borrowed version of a [`DataIdentifierCow`].

**Generic Parameters:**
- 'a

**Fields:**
- `marker_attributes: &'a DataMarkerAttributes` - Marker-specific request attributes
- `locale: &'a DataLocale` - The CLDR locale

**Methods:**

- `fn for_locale(locale: &'a DataLocale) -> Self` - Creates a [`DataIdentifierBorrowed`] for a borrowed [`DataLocale`].
- `fn for_marker_attributes(marker_attributes: &'a DataMarkerAttributes) -> Self` - Creates a [`DataIdentifierBorrowed`] for a borrowed [`DataMarkerAttributes`].
- `fn for_marker_attributes_and_locale(marker_attributes: &'a DataMarkerAttributes, locale: &'a DataLocale) -> Self` - Creates a [`DataIdentifierBorrowed`] for a borrowed [`DataMarkerAttributes`] and [`DataLocale`].
- `fn into_owned(self: Self) -> DataIdentifierCow<'static>` - Converts this [`DataIdentifierBorrowed`] into a [`DataIdentifierCow<'static>`].
- `fn as_cow(self: Self) -> DataIdentifierCow<'a>` - Borrows this [`DataIdentifierBorrowed`] as a [`DataIdentifierCow<'a>`].

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::request::DataIdentifierCow

*Struct*

A data identifier identifies a particular version of data, such as "English".

It is a wrapper around a [`DataLocale`] and a [`DataMarkerAttributes`].

✨ *Enabled with the `alloc` Cargo feature.*

**Generic Parameters:**
- 'a

**Fields:**
- `marker_attributes: alloc::borrow::Cow<'a, DataMarkerAttributes>` - Marker-specific request attributes
- `locale: DataLocale` - The CLDR locale

**Methods:**

- `fn as_borrowed(self: &'a Self) -> DataIdentifierBorrowed<'a>` - Borrows this [`DataIdentifierCow`] as a [`DataIdentifierBorrowed<'a>`].
- `fn from_locale(locale: DataLocale) -> Self` - Creates a [`DataIdentifierCow`] from an owned [`DataLocale`].
- `fn from_marker_attributes(marker_attributes: &'a DataMarkerAttributes) -> Self` - Creates a [`DataIdentifierCow`] from a borrowed [`DataMarkerAttributes`].
- `fn from_marker_attributes_owned(marker_attributes: Box<DataMarkerAttributes>) -> Self` - Creates a [`DataIdentifierCow`] from an owned [`DataMarkerAttributes`].
- `fn from_owned(marker_attributes: Box<DataMarkerAttributes>, locale: DataLocale) -> Self` - Creates a [`DataIdentifierCow`] from an owned [`DataMarkerAttributes`] and an owned [`DataLocale`].
- `fn from_borrowed_and_owned(marker_attributes: &'a DataMarkerAttributes, locale: DataLocale) -> Self` - Creates a [`DataIdentifierCow`] from a borrowed [`DataMarkerAttributes`] and an owned [`DataLocale`].
- `fn is_unknown(self: &Self) -> bool` - Returns whether this id is equal to the default.

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## icu_provider::request::DataMarkerAttributes

*Struct*

An additional key to identify data beyond a [`DataLocale`].

The is a loose wrapper around a string, with semantics defined by each [`DataMarker`](crate::DataMarker).

**Methods:**

- `fn try_from_str(s: &str) -> Result<&Self, AttributeParseError>` - Creates a borrowed [`DataMarkerAttributes`] from a borrowed string.
- `fn try_from_utf8(code_units: &[u8]) -> Result<&Self, AttributeParseError>` - Attempts to create a borrowed [`DataMarkerAttributes`] from a borrowed UTF-8 encoded byte slice.
- `fn try_from_string(s: String) -> Result<Box<Self>, AttributeParseError>` - Creates an owned [`DataMarkerAttributes`] from an owned string.
- `fn from_str_or_panic(s: &str) -> &Self` - Creates a borrowed [`DataMarkerAttributes`] from a borrowed string.
- `fn empty() -> &'static Self` - Creates an empty [`DataMarkerAttributes`].
- `fn as_str(self: &Self) -> &str` - Returns this [`DataMarkerAttributes`] as a `&str`.

**Traits:** Eq

**Trait Implementations:**

- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## icu_provider::request::DataRequest

*Struct*

The request type passed into all data provider implementations.

**Generic Parameters:**
- 'a

**Fields:**
- `id: DataIdentifierBorrowed<'a>` - The data identifier for which to load data.
- `metadata: DataRequestMetadata` - Metadata that may affect the behavior of the data provider.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## icu_provider::request::DataRequestMetadata

*Struct*

Metadata for data requests. This is currently empty, but it may be extended with options
for tuning locale fallback, buffer layout, and so forth.

**Fields:**
- `silent: bool` - Silent requests do not log errors. This can be used for exploratory querying, such as fallbacks.
- `attributes_prefix_match: bool` - Whether to allow prefix matches for the data marker attributes.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



