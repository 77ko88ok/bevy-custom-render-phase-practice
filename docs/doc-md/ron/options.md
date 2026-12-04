**ron > options**

# Module: options

## Contents

**Structs**

- [`Options`](#options) - Roundtrip serde options.

---

## ron::options::Options

*Struct*

Roundtrip serde options.

# Examples

```
use ron::{Options, extensions::Extensions};

let ron = Options::default()
    .with_default_extension(Extensions::IMPLICIT_SOME);

let de: Option<i32> = ron.from_str("42").unwrap();
let ser = ron.to_string(&de).unwrap();

assert_eq!(ser, "42");
```

**Fields:**
- `default_extensions: crate::extensions::Extensions` - Extensions that are enabled by default during serialization and
- `recursion_limit: Option<usize>` - Default recursion limit that is checked during serialization and

**Methods:**

- `fn from_reader<R, T>(self: &Self, rdr: R) -> SpannedResult<T>` - A convenience function for building a deserializer
- `fn from_str<'a, T>(self: &Self, s: &'a str) -> SpannedResult<T>` - A convenience function for building a deserializer
- `fn from_bytes<'a, T>(self: &Self, s: &'a [u8]) -> SpannedResult<T>` - A convenience function for building a deserializer
- `fn from_reader_seed<R, S, T>(self: &Self, rdr: R, seed: S) -> SpannedResult<T>` - A convenience function for building a deserializer
- `fn from_str_seed<'a, S, T>(self: &Self, s: &'a str, seed: S) -> SpannedResult<T>` - A convenience function for building a deserializer
- `fn from_bytes_seed<'a, S, T>(self: &Self, s: &'a [u8], seed: S) -> SpannedResult<T>` - A convenience function for building a deserializer
- `fn to_writer<W, T>(self: &Self, writer: W, value: &T) -> Result<()>` - Serializes `value` into `writer`.
- `fn to_writer_pretty<W, T>(self: &Self, writer: W, value: &T, config: PrettyConfig) -> Result<()>` - Serializes `value` into `writer` in a pretty way.
- `fn to_io_writer<W, T>(self: &Self, writer: W, value: &T) -> Result<()>` - Serializes `value` into `writer`.
- `fn to_io_writer_pretty<W, T>(self: &Self, writer: W, value: &T, config: PrettyConfig) -> Result<()>` - Serializes `value` into `writer` in a pretty way.
- `fn to_string<T>(self: &Self, value: &T) -> Result<String>` - Serializes `value` and returns it as string.
- `fn to_string_pretty<T>(self: &Self, value: &T, config: PrettyConfig) -> Result<String>` - Serializes `value` in the recommended RON layout in a pretty way.
- `fn with_default_extension(self: Self, default_extension: Extensions) -> Self` - Enable `default_extension` by default during serialization and deserialization.
- `fn without_default_extension(self: Self, default_extension: Extensions) -> Self` - Do NOT enable `default_extension` by default during serialization and deserialization.
- `fn with_recursion_limit(self: Self, recursion_limit: usize) -> Self` - Set a maximum recursion limit during serialization and deserialization.
- `fn without_recursion_limit(self: Self) -> Self` - Disable the recursion limit during serialization and deserialization.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



