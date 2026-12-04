**icu_provider > buf**

# Module: buf

## Contents

**Structs**

- [`BufferMarker`](#buffermarker) - [`DynamicDataMarker`] for raw buffers. Returned by [`BufferProvider`].

**Enums**

- [`BufferFormat`](#bufferformat) - An enum expressing all Serde formats known to ICU4X.

**Traits**

- [`BufferProvider`](#bufferprovider) - A data provider that returns opaque bytes.

---

## icu_provider::buf::BufferFormat

*Enum*

An enum expressing all Serde formats known to ICU4X.

**Variants:**
- `Json` - Serialize using JavaScript Object Notation (JSON), using the [`serde_json`] crate.
- `Bincode1` - Serialize using the [`bincode`] crate, version 1.
- `Postcard1` - Serialize using the [`postcard`] crate, version 1.

**Methods:**

- `fn check_available(self: &Self) -> Result<(), DataError>` - Returns an error if the buffer format is not enabled.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## icu_provider::buf::BufferMarker

*Struct*

[`DynamicDataMarker`] for raw buffers. Returned by [`BufferProvider`].

The data is expected to be deserialized before it can be used; see
[`DataPayload::into_deserialized`].

**Unit Struct**

**Traits:** DynamicDataMarker

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::buf::BufferProvider

*Trait*

A data provider that returns opaque bytes.

Generally, these bytes are expected to be deserializable with Serde. To get an object
implementing [`DataProvider`] via Serde, use [`as_deserializing()`].

Passing a  `BufferProvider` to a `*_with_buffer_provider` constructor requires enabling
the deserialization Cargo feature for the expected format(s):
- `deserialize_json`
- `deserialize_postcard_1`
- `deserialize_bincode_1`

Along with [`DataProvider`], this is one of the two foundational traits in this crate.

[`BufferProvider`] can be made into a trait object. It is used over FFI.

# Examples

```
# #[cfg(feature = "deserialize_json")] {
use icu_locale_core::data_locale;
use icu_provider::hello_world::*;
use icu_provider::prelude::*;
use std::borrow::Cow;

let buffer_provider = HelloWorldProvider.into_json_provider();

// Deserializing manually
assert_eq!(
    serde_json::from_slice::<HelloWorld>(
        buffer_provider
            .load_data(
                HelloWorldV1::INFO,
                DataRequest {
                    id: DataIdentifierBorrowed::for_locale(&data_locale!(
                        "de"
                    )),
                    ..Default::default()
                }
            )
            .expect("load should succeed")
            .payload
            .get()
    )
    .expect("should deserialize"),
    HelloWorld {
        message: Cow::Borrowed("Hallo Welt"),
    },
);

// Deserialize automatically
let deserializing_provider: &dyn DataProvider<HelloWorldV1> =
    &buffer_provider.as_deserializing();

assert_eq!(
    deserializing_provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(&data_locale!("de")),
            ..Default::default()
        })
        .expect("load should succeed")
        .payload
        .get(),
    &HelloWorld {
        message: Cow::Borrowed("Hallo Welt"),
    },
);
# }
```

[`as_deserializing()`]: AsDeserializingBufferProvider::as_deserializing



