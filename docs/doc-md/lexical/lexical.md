**lexical**

# Module: lexical

## Contents

**Functions**

- [`parse`](#parse) - High-level conversion of decimal-encoded bytes to a number.
- [`parse_partial`](#parse_partial) - High-level, partial conversion of decimal-encoded bytes to a number.
- [`parse_partial_with_options`](#parse_partial_with_options) - High-level, partial conversion of bytes to a number with custom parsing
- [`parse_with_options`](#parse_with_options) - High-level conversion of bytes to a number with custom parsing options.
- [`to_string`](#to_string) - High-level conversion of a number to a decimal-encoded string.
- [`to_string_with_options`](#to_string_with_options) - High-level conversion of a number to a string with custom writing options.

---

## lexical::parse

*Function*

High-level conversion of decimal-encoded bytes to a number.

This function only returns a value if the entire string is
successfully parsed.

* `bytes`   - Byte slice to convert to number.

# Examples

```rust
# use lexical::Error;
// Create our error.
fn error<T>(r: lexical::Result<T>) -> Error {
    r.err().unwrap()
}

// String overloads
assert_eq!(lexical::parse::<i32, _>("5"), Ok(5));
assert!(lexical::parse::<i32, _>("1a").err().unwrap().is_invalid_digit());
assert_eq!(lexical::parse::<f32, _>("0"), Ok(0.0));
assert_eq!(lexical::parse::<f32, _>("1.0"), Ok(1.0));
assert_eq!(lexical::parse::<f32, _>("1."), Ok(1.0));

// Bytes overloads
assert_eq!(lexical::parse::<i32, _>(b"5"), Ok(5));
assert!(lexical::parse::<f32, _>(b"1a").err().unwrap().is_invalid_digit());
assert_eq!(lexical::parse::<f32, _>(b"0"), Ok(0.0));
assert_eq!(lexical::parse::<f32, _>(b"1.0"), Ok(1.0));
assert_eq!(lexical::parse::<f32, _>(b"1."), Ok(1.0));
# assert_eq!(lexical::parse::<f32, _>(b"5.002868148396374"), Ok(5.002868148396374));
# assert_eq!(lexical::parse::<f64, _>(b"5.002868148396374"), Ok(5.002868148396374));
```

```rust
fn parse<N, Bytes>(bytes: Bytes) -> Result<N>
```



## lexical::parse_partial

*Function*

High-level, partial conversion of decimal-encoded bytes to a number.

This functions parses as many digits as possible, returning the parsed
value and the number of digits processed if at least one character
is processed. If another error, such as numerical overflow or underflow
occurs, this function returns the error code and the index at which
the error occurred.

* `bytes`   - Byte slice to convert to number.

# Examples

```rust
// String overloads
assert_eq!(lexical::parse_partial::<i32, _>("5"), Ok((5, 1)));
assert_eq!(lexical::parse_partial::<i32, _>("1a"), Ok((1, 1)));
assert_eq!(lexical::parse_partial::<f32, _>("0"), Ok((0.0, 1)));
assert_eq!(lexical::parse_partial::<f32, _>("1.0"), Ok((1.0, 3)));
assert_eq!(lexical::parse_partial::<f32, _>("1."), Ok((1.0, 2)));

// Bytes overloads
assert_eq!(lexical::parse_partial::<i32, _>(b"5"), Ok((5, 1)));
assert_eq!(lexical::parse_partial::<i32, _>(b"1a"), Ok((1, 1)));
assert_eq!(lexical::parse_partial::<f32, _>(b"0"), Ok((0.0, 1)));
assert_eq!(lexical::parse_partial::<f32, _>(b"1.0"), Ok((1.0, 3)));
assert_eq!(lexical::parse_partial::<f32, _>(b"1."), Ok((1.0, 2)));
# assert_eq!(lexical::parse_partial::<f32, _>(b"5.002868148396374"), Ok((5.002868148396374, 17)));
# assert_eq!(lexical::parse_partial::<f64, _>(b"5.002868148396374"), Ok((5.002868148396374, 17)));
```

```rust
fn parse_partial<N, Bytes>(bytes: Bytes) -> Result<(N, usize)>
```



## lexical::parse_partial_with_options

*Function*

High-level, partial conversion of bytes to a number with custom parsing
options.

This functions parses as many digits as possible, returning the parsed
value and the number of digits processed if at least one character
is processed. If another error, such as numerical overflow or underflow
occurs, this function returns the error code and the index at which
the error occurred.

* `FORMAT`  - Packed struct containing the number format.
* `bytes`   - Byte slice to convert to number.
* `options` - Options to specify number parsing.

# Panics

If the provided `FORMAT` is not valid, the function may panic. Please
ensure `is_valid()` is called prior to using the format, or checking
its validity using a static assertion.

# Examples

```rust
const FORMAT: u128 = lexical::format::STANDARD;
const OPTIONS: lexical::ParseFloatOptions = lexical::ParseFloatOptions::builder()
    .exponent(b'^')
    .decimal_point(b',')
    .build_strict();
assert_eq!(lexical::parse_partial_with_options::<f32, _, FORMAT>("0", &OPTIONS), Ok((0.0, 1)));
assert_eq!(lexical::parse_partial_with_options::<f32, _, FORMAT>("1,2345", &OPTIONS), Ok((1.2345, 6)));
assert_eq!(lexical::parse_partial_with_options::<f32, _, FORMAT>("1,2345^4", &OPTIONS), Ok((12345.0, 8)));
```

```rust
fn parse_partial_with_options<N, Bytes, const FORMAT>(bytes: Bytes, options: &<N as >::Options) -> Result<(N, usize)>
```



## lexical::parse_with_options

*Function*

High-level conversion of bytes to a number with custom parsing options.

This function only returns a value if the entire string is
successfully parsed.

* `FORMAT`  - Packed struct containing the number format.
* `bytes`   - Byte slice to convert to number.
* `options` - Options to specify number parsing.

# Panics

If the provided `FORMAT` is not valid, the function may panic. Please
ensure `is_valid()` is called prior to using the format, or checking
its validity using a static assertion.

# Examples

```rust
const FORMAT: u128 = lexical::format::STANDARD;
const OPTIONS: lexical::ParseFloatOptions = lexical::ParseFloatOptions::builder()
    .exponent(b'^')
    .decimal_point(b',')
    .build_strict();
assert_eq!(lexical::parse_with_options::<f32, _, FORMAT>("0", &OPTIONS), Ok(0.0));
assert_eq!(lexical::parse_with_options::<f32, _, FORMAT>("1,2345", &OPTIONS), Ok(1.2345));
assert_eq!(lexical::parse_with_options::<f32, _, FORMAT>("1,2345^4", &OPTIONS), Ok(12345.0));
```

```rust
fn parse_with_options<N, Bytes, const FORMAT>(bytes: Bytes, options: &<N as >::Options) -> Result<N>
```



## lexical::to_string

*Function*

High-level conversion of a number to a decimal-encoded string.

* `n`       - Number to convert to string.

# Examples

```rust
assert_eq!(lexical::to_string(5), "5");
assert_eq!(lexical::to_string(0.0), "0.0");
```

```rust
fn to_string<N>(n: N) -> alloc::string::String
```



## lexical::to_string_with_options

*Function*

High-level conversion of a number to a string with custom writing options.

* `FORMAT`  - Packed struct containing the number format.
* `n`       - Number to convert to string.
* `options` - Options to specify number writing.

# Examples

```rust
const FORMAT: u128 = lexical::format::STANDARD;
const OPTIONS: lexical::WriteFloatOptions = lexical::WriteFloatOptions::builder()
    .trim_floats(true)
    .build_strict();
assert_eq!(lexical::to_string_with_options::<_, FORMAT>(0.0, &OPTIONS), "0");
assert_eq!(lexical::to_string_with_options::<_, FORMAT>(123.456, &OPTIONS), "123.456");
```

```rust
fn to_string_with_options<N, const FORMAT>(n: N, options: &<N as >::Options) -> alloc::string::String
```



