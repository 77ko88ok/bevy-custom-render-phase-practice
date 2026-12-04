**icu_provider > marker_full**

# Module: marker_full

## Contents

**Structs**

- [`DataMarkerId`](#datamarkerid) - The ID of a data marker.
- [`DataMarkerIdHash`](#datamarkeridhash) - A compact hash of a [`DataMarkerInfo`]. Useful for keys in maps.
- [`DataMarkerInfo`](#datamarkerinfo) - Used for loading data from a dynamic ICU4X data provider.
- [`ErasedMarker`](#erasedmarker) - A marker for the given `DataStruct`.
- [`NeverMarker`](#nevermarker) - A [`DynamicDataMarker`] that never returns data.

**Traits**

- [`DataMarker`](#datamarker) - A [`DynamicDataMarker`] with a [`DataMarkerInfo`] attached.
- [`DataMarkerExt`](#datamarkerext) - Extension trait for methods on [`DataMarker`]
- [`DynamicDataMarker`](#dynamicdatamarker) - Trait marker for data structs. All types delivered by the data provider must be associated with

---

## icu_provider::marker_full::DataMarker

*Trait*

A [`DynamicDataMarker`] with a [`DataMarkerInfo`] attached.

Structs implementing this trait are normally generated with the [`data_struct!`] macro.

Implementing this trait enables this marker to be used with the main [`DataProvider`] trait.
Most markers should be associated with a specific marker and should therefore implement this
trait.

[`BufferMarker`] is an example of a marker that does _not_ implement this trait.

Note: `DataMarker`s are quasi-const-generic compile-time objects, and as such are expected
to be unit structs. As this is not something that can be enforced by the type system, we
currently only have a `'static` bound on them (which is needed by a lot of our code).

[`data_struct!`]: crate::data_struct
[`DataProvider`]: crate::DataProvider
[`BufferMarker`]: crate::buf::BufferMarker

**Methods:**

- `INFO`: The single [`DataMarkerInfo`] associated with this marker.



## icu_provider::marker_full::DataMarkerExt

*Trait*

Extension trait for methods on [`DataMarker`]

**Methods:**

- `bind`: Binds a [`DataMarker`] to a provider supporting it.
- `make_locale`: Constructs a [`DataLocale`] using fallback preferences from this [`DataMarker`].



## icu_provider::marker_full::DataMarkerId

*Struct*

The ID of a data marker.

This is generally a [`DataMarkerIdHash`]. If debug assertions or the `export` Cargo feature
are enabled, this also contains a human-readable string for an improved `Debug` implementation.

**Methods:**

- `fn hashed(self: Self) -> DataMarkerIdHash` - Gets a platform-independent hash of a [`DataMarkerId`].

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_provider::marker_full::DataMarkerIdHash

*Struct*

A compact hash of a [`DataMarkerInfo`]. Useful for keys in maps.

The hash will be stable over time within major releases.

**Tuple Struct**: `()`

**Methods:**

- `fn to_bytes(self: Self) -> [u8; 4]` - Gets the hash value as a byte array.

**Traits:** Copy, ZeroMapKV, Eq, EqULE

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **ULE**
  - `fn validate_bytes(bytes_all: &[u8]) -> Result<(), zerovec::ule::UleError>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`



## icu_provider::marker_full::DataMarkerInfo

*Struct*

Used for loading data from a dynamic ICU4X data provider.

A data marker is tightly coupled with the code that uses it to load data at runtime.
Executables can be searched for [`DataMarkerInfo`] instances to produce optimized data files.
Therefore, users should not generally create [`DataMarkerInfo`] instances; they should instead use
the ones exported by a component.

**Fields:**
- `id: DataMarkerId` - The ID of this marker.
- `is_singleton: bool` - Whether this data marker only has a single payload, not keyed by a data identifier.
- `has_checksum: bool` - Whether this data marker uses checksums for integrity purposes.
- `fallback_config: crate::fallback::LocaleFallbackConfig` - The fallback to use for this data marker.

**Methods:**

- `fn from_id(id: DataMarkerId) -> Self` - See [`Default::default`]
- `fn match_marker(self: Self, marker: Self) -> Result<(), DataError>` - Returns [`Ok`] if this data marker matches the argument, or the appropriate error.
- `fn make_locale(self: Self, locale: LocalePreferences) -> DataLocale` - Constructs a [`DataLocale`] for this [`DataMarkerInfo`].

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_provider::marker_full::DynamicDataMarker

*Trait*

Trait marker for data structs. All types delivered by the data provider must be associated with
something implementing this trait.

Data markers normally generated with the [`data_marker`](crate::data_marker) macro.

Also see [`DataMarker`].

Note: [`DynamicDataMarker`]s are quasi-const-generic compile-time objects, and as such are expected
to be unit structs. As this is not something that can be enforced by the type system, we
currently only have a `'static` bound on them (which is needed by a lot of our code).

# Examples

Manually implementing [`DynamicDataMarker`] for a custom type:

```
use icu_provider::prelude::*;
use std::borrow::Cow;

#[derive(yoke::Yokeable, zerofrom::ZeroFrom)]
struct MyDataStruct<'data> {
    message: Cow<'data, str>,
}

struct MyDataStructMarker;

impl DynamicDataMarker for MyDataStructMarker {
    type DataStruct = MyDataStruct<'static>;
}

// We can now use MyDataStruct with DataProvider:
let s = MyDataStruct {
    message: Cow::Owned("Hello World".into()),
};
let payload = DataPayload::<MyDataStructMarker>::from_owned(s);
assert_eq!(payload.get().message, "Hello World");
```

[`data_struct`]: crate::data_struct

**Methods:**

- `DataStruct`: A type that implements [`Yokeable`]. This should typically be the `'static` version of a



## icu_provider::marker_full::ErasedMarker

*Struct*

A marker for the given `DataStruct`.

**Generic Parameters:**
- DataStruct

**Tuple Struct**: `()`

**Traits:** DynamicDataMarker, Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_provider::marker_full::NeverMarker

*Struct*

A [`DynamicDataMarker`] that never returns data.

All types that have non-blanket impls of `DataProvider<M>` are expected to explicitly
implement `DataProvider<NeverMarker<Y>>`, returning [`DataErrorKind::MarkerNotFound`].
See [`impl_data_provider_never_marker!`].

[`DataErrorKind::MarkerNotFound`]: crate::DataErrorKind::MarkerNotFound
[`impl_data_provider_never_marker!`]: crate::marker::impl_data_provider_never_marker

# Examples

```
use icu_locale_core::data_locale;
use icu_provider::hello_world::*;
use icu_provider::marker::NeverMarker;
use icu_provider::prelude::*;

let buffer_provider = HelloWorldProvider.into_json_provider();

let result = DataProvider::<NeverMarker<HelloWorld<'static>>>::load(
    &buffer_provider.as_deserializing(),
    DataRequest {
        id: DataIdentifierBorrowed::for_locale(&data_locale!("en")),
        ..Default::default()
    },
);

assert!(matches!(
    result,
    Err(DataError {
        kind: DataErrorKind::MarkerNotFound,
        ..
    })
));
```

**Generic Parameters:**
- Y

**Tuple Struct**: `()`

**Traits:** Copy, DynamicDataMarker, DataMarker

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



