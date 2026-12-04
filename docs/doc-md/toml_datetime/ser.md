**toml_datetime > ser**

# Module: ser

## Contents

**Structs**

- [`DatetimeSerializer`](#datetimeserializer) - Serializer / format support for emitting [`Datetime`][crate::Datetime]

**Enums**

- [`SerializerError`](#serializererror) - See [`DatetimeSerializer`]

**Functions**

- [`is_datetime`](#is_datetime) - Check if serializing a [`Datetime`][crate::Datetime]

---

## toml_datetime::ser::DatetimeSerializer

*Struct*

Serializer / format support for emitting [`Datetime`][crate::Datetime]

**Methods:**

- `fn new() -> Self` - Create a serializer to emit [`Datetime`][crate::Datetime]
- `fn serialize_field<T>(self: & mut Self, key: &'static str, value: &T) -> Result<(), SerializerError>` - See [`serde_core::ser::SerializeStruct::serialize_field`]
- `fn end(self: Self) -> Result<crate::Datetime, SerializerError>` - See [`serde_core::ser::SerializeStruct::end`]

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## toml_datetime::ser::SerializerError

*Enum*

See [`DatetimeSerializer`]

**Variants:**
- `InvalidFormat(crate::DatetimeParseError)` - Unsupported datetime format
- `InvalidProtocol` - Unsupported serialization protocol

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, formatter: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Error**
  - `fn custom<T>(_msg: T) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## toml_datetime::ser::is_datetime

*Function*

Check if serializing a [`Datetime`][crate::Datetime]

```rust
fn is_datetime(name: &'static str) -> bool
```



