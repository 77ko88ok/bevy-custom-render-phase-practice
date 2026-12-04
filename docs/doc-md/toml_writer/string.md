**toml_writer > string**

# Module: string

## Contents

**Structs**

- [`TomlKey`](#tomlkey)
- [`TomlKeyBuilder`](#tomlkeybuilder)
- [`TomlString`](#tomlstring)
- [`TomlStringBuilder`](#tomlstringbuilder) - Describes how a TOML string (key or value) should be formatted.

---

## toml_writer::string::TomlKey

*Struct*

**Generic Parameters:**
- 's

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **WriteTomlKey**
  - `fn write_toml_key<W>(self: &Self, writer: & mut W) -> core::fmt::Result`



## toml_writer::string::TomlKeyBuilder

*Struct*

**Generic Parameters:**
- 's

**Methods:**

- `fn new(decoded: &'s str) -> Self`
- `fn as_default(self: &Self) -> TomlKey<'s>`
- `fn as_unquoted(self: &Self) -> Option<TomlKey<'s>>`
- `fn as_literal(self: &Self) -> Option<TomlKey<'s>>`
- `fn as_basic_pretty(self: &Self) -> Option<TomlKey<'s>>`
- `fn as_basic(self: &Self) -> TomlKey<'s>`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## toml_writer::string::TomlString

*Struct*

**Generic Parameters:**
- 's

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **WriteTomlValue**
  - `fn write_toml_value<W>(self: &Self, writer: & mut W) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## toml_writer::string::TomlStringBuilder

*Struct*

Describes how a TOML string (key or value) should be formatted.

# Example

```rust
# #[cfg(feature = "alloc")] {
# use toml_writer::ToTomlValue as _;
let string = "Hello
world!
";
let string = toml_writer::TomlStringBuilder::new(string).as_default();
let string = string.to_toml_value();
assert_eq!(string, r#""""
Hello
world!
""""#);
# }
```

**Generic Parameters:**
- 's

**Methods:**

- `fn new(decoded: &'s str) -> Self`
- `fn as_default(self: &Self) -> TomlString<'s>`
- `fn as_literal(self: &Self) -> Option<TomlString<'s>>`
- `fn as_ml_literal(self: &Self) -> Option<TomlString<'s>>`
- `fn as_basic_pretty(self: &Self) -> Option<TomlString<'s>>`
- `fn as_ml_basic_pretty(self: &Self) -> Option<TomlString<'s>>`
- `fn as_basic(self: &Self) -> TomlString<'s>`
- `fn as_ml_basic(self: &Self) -> TomlString<'s>`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



