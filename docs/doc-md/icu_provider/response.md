**icu_provider > response**

# Module: response

## Contents

**Structs**

- [`Cart`](#cart) - The type of the "cart" that is used by [`DataPayload`].
- [`DataPayload`](#datapayload) - A container for data payloads returned from a data provider.
- [`DataPayloadOr`](#datapayloador) - A container for data payloads with storage for something else.
- [`DataResponse`](#dataresponse) - A response object containing an object as payload and metadata about it.
- [`DataResponseMetadata`](#dataresponsemetadata) - A response object containing metadata about the returned data.

---

## icu_provider::response::Cart

*Struct*

The type of the "cart" that is used by [`DataPayload`].

This type is public but the inner cart type is private. To create a
[`Yoke`] with this cart, use [`Cart::try_make_yoke`]. Then, convert
it to a [`DataPayload`] with [`DataPayload::from_yoked_buffer`].

**Tuple Struct**: `()`

**Methods:**

- `fn try_make_yoke<Y, F, E>(cart: Box<[u8]>, f: F) -> Result<Yoke<Y, Option<Self>>, E>` - Creates a `Yoke<Y, Option<Cart>>` from owned bytes by applying `f`.

**Traits:** CloneableCart, StableDeref

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_provider::response::DataPayload

*Struct*

A container for data payloads returned from a data provider.

[`DataPayload`] is built on top of the [`yoke`] framework, which allows for cheap, zero-copy
operations on data via the use of self-references.

The type of the data stored in [`DataPayload`] is determined by the [`DynamicDataMarker`] type parameter.

## Accessing the data

To get a reference to the data inside [`DataPayload`], use [`DataPayload::get()`]. If you need
to store the data for later use, you need to store the [`DataPayload`] itself, since `get` only
returns a reference with an ephemeral lifetime.

## Mutating the data

To modify the data stored in a [`DataPayload`], use [`DataPayload::with_mut()`].

## Transforming the data to a different type

To transform a [`DataPayload`] to a different type backed by the same data store (cart), use
[`DataPayload::map_project()`] or one of its sister methods.

# Cargo feature: `sync`

By default, the payload uses non-concurrent reference counting internally, and hence is neither
[`Sync`] nor [`Send`]; if these traits are required, the `sync` Cargo feature can be enabled.

# Examples

Basic usage, using the `HelloWorldV1` marker:

```
use icu_provider::hello_world::*;
use icu_provider::prelude::*;
use std::borrow::Cow;

let payload = DataPayload::<HelloWorldV1>::from_owned(HelloWorld {
    message: Cow::Borrowed("Demo"),
});

assert_eq!("Demo", payload.get().message);
```

**Generic Parameters:**
- M

**Tuple Struct**: `()`

**Methods:**

- `fn from_owned(data: <M as >::DataStruct) -> Self` - Convert a fully owned (`'static`) data struct into a [`DataPayload`].
- `fn from_static_ref(data: &'static <M as >::DataStruct) -> Self` - Construct a [`DataPayload`] from a static reference.
- `fn with_mut<'a, F>(self: &'a  mut Self, f: F)` - Mutate the data contained in this [`DataPayload`].
- `fn get<'a>(self: &'a Self) -> &'a <<M as >::DataStruct as Yokeable>::Output` - Borrows the underlying data.
- `fn get_static(self: &Self) -> Option<&'static <<M as >::DataStruct as Yokeable>::Output>` - Borrows the underlying data statically if possible.
- `fn map_project<M2, F>(self: Self, f: F) -> DataPayload<M2>` - Maps `DataPayload<M>` to `DataPayload<M2>` by projecting it with [`Yoke::map_project`].
- `fn map_project_cloned<'this, M2, F>(self: &'this Self, f: F) -> DataPayload<M2>` - Version of [`DataPayload::map_project()`] that borrows `self` instead of moving `self`.
- `fn try_map_project<M2, F, E>(self: Self, f: F) -> Result<DataPayload<M2>, E>` - Version of [`DataPayload::map_project()`] that bubbles up an error from `f`.
- `fn try_map_project_cloned<'this, M2, F, E>(self: &'this Self, f: F) -> Result<DataPayload<M2>, E>` - Version of [`DataPayload::map_project_cloned()`] that  bubbles up an error from `f`.
- `fn cast<M2>(self: Self) -> DataPayload<M2>` - Convert between two [`DynamicDataMarker`] types that are compatible with each other
- `fn cast_ref<M2>(self: &Self) -> &DataPayload<M2>` - Convert between two [`DynamicDataMarker`] types that are compatible with each other
- `fn dynamic_cast<M2>(self: Self) -> Result<DataPayload<M2>, DataError>` - Convert a [`DataPayload`] to one of the same type with runtime type checking.
- `fn dynamic_cast_mut<M2>(self: & mut Self) -> Result<& mut DataPayload<M2>, DataError>` - Convert a mutable reference of a [`DataPayload`] to another mutable reference
- `fn from_static_str(s: &'static str) -> DataPayload<HelloWorldV1>` - Make a [`DataPayload`]`<`[`HelloWorldV1`]`>` from a static string slice.
- `fn from_owned_buffer(buffer: Box<[u8]>) -> Self` - Converts an owned byte buffer into a `DataPayload<BufferMarker>`.
- `fn from_yoked_buffer(yoke: Yoke<&'static [u8], Option<Cart>>) -> Self` - Converts a yoked byte buffer into a `DataPayload<BufferMarker>`.
- `fn from_static_buffer(buffer: &'static [u8]) -> Self` - Converts a static byte buffer into a `DataPayload<BufferMarker>`.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Default**
  - `fn default() -> Self`



## icu_provider::response::DataPayloadOr

*Struct*

A container for data payloads with storage for something else.

The type parameter `O` is stored as part of the interior enum, leading to
better stack size optimization. `O` can be as large as the [`DataPayload`]
minus two usizes without impacting stack size.

# Examples

Create and use [`DataPayloadOr`]:

```
use icu_locale_core::data_locale;
use icu_provider::DataPayloadOr;
use icu_provider::hello_world::*;
use icu_provider::prelude::*;

let response: DataResponse<HelloWorldV1> = HelloWorldProvider
    .load(DataRequest {
        id: DataIdentifierBorrowed::for_locale(&data_locale!("de")),
        ..Default::default()
    })
    .expect("Loading should succeed");

let payload_some =
    DataPayloadOr::<HelloWorldV1, ()>::from_payload(response.payload);
let payload_none = DataPayloadOr::<HelloWorldV1, ()>::from_other(());

assert_eq!(
    payload_some.get(),
    Ok(&HelloWorld {
        message: "Hallo Welt".into()
    })
);
assert_eq!(payload_none.get(), Err(&()));
```

Stack size comparison:

```
use icu_provider::prelude::*;
use icu_provider::DataPayloadOr;

const W: usize = size_of::<usize>();

// Data struct is 3 usizes:
icu_provider::data_marker!(SampleV1, [usize; 3]);

// DataPayload adds a usize for a total of 4 usizes:
assert_eq!(W * 4, size_of::<DataPayload<SampleV1>>());

// Option<DataPayload> balloons to 5 usizes:
assert_eq!(W * 5, size_of::<Option<DataPayload<SampleV1>>>());

// But, using DataPayloadOr is the same size as DataPayload:
assert_eq!(W * 4, size_of::<DataPayloadOr<SampleV1, ()>>());

// The largest optimized Other type is two usizes smaller than the DataPayload:
assert_eq!(W * 4, size_of::<DataPayloadOr<SampleV1, [usize; 1]>>());
assert_eq!(W * 4, size_of::<DataPayloadOr<SampleV1, [usize; 2]>>());
assert_eq!(W * 5, size_of::<DataPayloadOr<SampleV1, [usize; 3]>>());
```

**Generic Parameters:**
- M
- O

**Tuple Struct**: `()`

**Methods:**

- `fn from_payload(payload: DataPayload<M>) -> Self` - Creates a [`DataPayloadOr`] from a [`DataPayload`].
- `fn from_other(other: O) -> Self` - Creates a [`DataPayloadOr`] from the other type `O`.
- `fn is_payload(self: &Self) -> bool` - Returns whether this object represents a [`DataPayload`].
- `fn get<'a>(self: &'a Self) -> Result<&'a <<M as >::DataStruct as Yokeable>::Output, &'a O>` - Gets the value from this [`DataPayload`] as `Ok` or the other type as `Err`.
- `fn into_inner(self: Self) -> Result<DataPayload<M>, O>` - Consumes this [`DataPayloadOr`], returning either the wrapped
- `fn map_other<O2, impl FnOnce(O) -> O2>(self: Self, f: impl Trait) -> DataPayloadOr<M, O2>` - Maps the Other type to a new Other type.
- `fn cast<M2>(self: Self) -> DataPayloadOr<M2, O>` - Maps the Marker type to a compatible Marker type.
- `fn none() -> Self` - Convenience function to return the other type with value `()`
- `fn get_option<'a>(self: &'a Self) -> Option<&'a <<M as >::DataStruct as Yokeable>::Output>` - Convenience function to return `Some` or `None` for other type `()`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## icu_provider::response::DataResponse

*Struct*

A response object containing an object as payload and metadata about it.

**Generic Parameters:**
- M

**Fields:**
- `metadata: DataResponseMetadata` - Metadata about the returned object.
- `payload: DataPayload<M>` - The object itself

**Methods:**

- `fn cast<M2>(self: Self) -> DataResponse<M2>` - Convert between two [`DynamicDataMarker`] types that are compatible with each other
- `fn dynamic_cast<M2>(self: Self) -> Result<DataResponse<M2>, DataError>` - Convert a [`DataResponse`] to one of the same type with runtime type checking.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## icu_provider::response::DataResponseMetadata

*Struct*

A response object containing metadata about the returned data.

**Fields:**
- `locale: Option<crate::DataLocale>` - The resolved locale of the returned data, if locale fallbacking was performed.
- `buffer_format: Option<crate::buf::BufferFormat>` - The format of the buffer for buffer-backed data, if known (for example, JSON).
- `checksum: Option<u64>` - An optional checksum. This can be used to ensure consistency across different markers.

**Methods:**

- `fn with_checksum(self: Self, checksum: u64) -> Self` - Sets the checksum.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



