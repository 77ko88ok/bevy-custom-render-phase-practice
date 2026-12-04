**erased_serde > error**

# Module: error

## Contents

**Structs**

- [`Error`](#error) - Error when a `Serializer` or `Deserializer` trait object fails.

**Type Aliases**

- [`Result`](#result) - Result type alias where the error is `erased_serde::Error`.

---

## erased_serde::error::Error

*Struct*

Error when a `Serializer` or `Deserializer` trait object fails.

**Traits:** Error

**Trait Implementations:**

- **Error**
  - `fn custom<T>(msg: T) -> Self`
- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **Error**
  - `fn custom<T>(msg: T) -> Self`
  - `fn invalid_type(unexpected: serde::de::Unexpected, expected: &dyn Expected) -> Self`
  - `fn invalid_value(unexpected: serde::de::Unexpected, expected: &dyn Expected) -> Self`
  - `fn invalid_length(len: usize, expected: &dyn Expected) -> Self`
  - `fn unknown_variant(variant: &str, expected: &'static [&'static str]) -> Self`
  - `fn unknown_field(field: &str, expected: &'static [&'static str]) -> Self`
  - `fn missing_field(field: &'static str) -> Self`
  - `fn duplicate_field(field: &'static str) -> Self`



## erased_serde::error::Result

*Type Alias*: `core::result::Result<T, Error>`

Result type alias where the error is `erased_serde::Error`.



