**lexical_util > format**

# Module: format

## Contents

**Functions**

- [`format_error`](#format_error) - Get the error type from the format packed struct.
- [`format_is_valid`](#format_is_valid) - Determine if the format packed struct is valid.

**Constants**

- [`STANDARD`](#standard) - Standard number format. This is identical to the Rust string format.

---

## lexical_util::format::STANDARD

*Constant*: `u128`

Standard number format. This is identical to the Rust string format.



## lexical_util::format::format_error

*Function*

Get the error type from the format packed struct.

An error type of `Error::Success` means the format is valid, any
other error signifies an invalid format.

```rust
fn format_error<const FORMAT>() -> crate::error::Error
```



## lexical_util::format::format_is_valid

*Function*

Determine if the format packed struct is valid.

```rust
fn format_is_valid<const FORMAT>() -> bool
```



