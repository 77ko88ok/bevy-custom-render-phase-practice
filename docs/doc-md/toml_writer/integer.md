**toml_writer > integer**

# Module: integer

## Contents

**Structs**

- [`TomlInteger`](#tomlinteger) - Helper struct for formatting TOML integers.
- [`TomlIntegerFormat`](#tomlintegerformat) - Describes how a TOML integer should be formatted.

---

## toml_writer::integer::TomlInteger

*Struct*

Helper struct for formatting TOML integers.

This may be constructed by calling [`TomlIntegerFormat::format()`].

**Generic Parameters:**
- N

**Methods:**

- `fn new(value: N) -> Self` - Apply default formatting

**Traits:** Copy

**Trait Implementations:**

- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> fmt::Result`



## toml_writer::integer::TomlIntegerFormat

*Struct*

Describes how a TOML integer should be formatted.

# Example

```rust
# #[cfg(feature = "alloc")] {
# use toml_writer::ToTomlValue as _;
let format = toml_writer::TomlIntegerFormat::new().as_hex_lower();
let number = 10;
let number = format.format(number).unwrap_or(toml_writer::TomlInteger::new(number));
let number = number.to_toml_value();
assert_eq!(number, "0xa");
# }
```

**Methods:**

- `fn new() -> Self` - Creates a new integer format (decimal).
- `fn as_decimal(self: Self) -> Self` - Sets the format to decimal.
- `fn as_hex_upper(self: Self) -> Self` - Sets the format to hexadecimal with all characters in uppercase.
- `fn as_hex_lower(self: Self) -> Self` - Sets the format to hexadecimal with all characters in lowercase.
- `fn as_octal(self: Self) -> Self` - Sets the format to octal.
- `fn as_binary(self: Self) -> Self` - Sets the format to binary.
- `fn format<N>(self: Self, value: N) -> Option<TomlInteger<N>>` - Formats `value` as a TOML integer.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



