**toml_writer > integer > TomlIntegerFormat**

# Module: integer::TomlIntegerFormat

## Contents

**Functions**

- [`format`](#format) - Formats `value` as a TOML integer.

---

## toml_writer::integer::TomlIntegerFormat::format

*Function*

Formats `value` as a TOML integer.

Returns `None` if the value cannot be formatted
(e.g. value is negative and the radix is not decimal).

```rust
fn format<N>(self: Self, value: N) -> Option<TomlInteger<N>>
```



