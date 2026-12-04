**lexical_core**

# Module: lexical_core

## Contents

**Functions**

- [`parse`](#parse) - Parse complete number from string.
- [`parse_partial`](#parse_partial) - Parse partial number from string.
- [`parse_partial_with_options`](#parse_partial_with_options) - Parse partial number from string with custom parsing options.
- [`parse_with_options`](#parse_with_options) - Parse complete number from string with custom parsing options.
- [`write`](#write) - Write number to string.
- [`write_with_options`](#write_with_options) - Write number to string with custom options.

**Traits**

- [`FromLexical`](#fromlexical) - Trait for numerical types that can be parsed from bytes.
- [`FromLexicalWithOptions`](#fromlexicalwithoptions) - Trait for numerical types that can be parsed from bytes with custom options.
- [`ToLexical`](#tolexical) - Trait for numerical types that can be serialized to bytes.
- [`ToLexicalWithOptions`](#tolexicalwithoptions) - Trait for numerical types that can be serialized to bytes with custom

---

## lexical_core::FromLexical

*Trait*

Trait for numerical types that can be parsed from bytes.

**Methods:**

- `from_lexical`: Checked parser for a string-to-number conversion.
- `from_lexical_partial`: Checked parser for a string-to-number conversion.



## lexical_core::FromLexicalWithOptions

*Trait*

Trait for numerical types that can be parsed from bytes with custom options.

The [`Options`][Self::Options] type specifies the configurable
options to provide.

**Methods:**

- `Options`: Custom formatting options for parsing a number.
- `from_lexical_with_options`: Checked parser for a string-to-number conversion.
- `from_lexical_partial_with_options`: Checked parser for a string-to-number conversion.



## lexical_core::ToLexical

*Trait*

Trait for numerical types that can be serialized to bytes.

To determine the number of bytes required to serialize a value to
string, check the associated constants from a required trait:
- [`FORMATTED_SIZE`]: The number of bytes required for any number for any
  radix, that is, `2` to `36`.
- [`FORMATTED_SIZE_DECIMAL`]: The number of bytes required for decimal (base
  10) numbers.

[`FORMATTED_SIZE`]: crate::FormattedSize::FORMATTED_SIZE
[`FORMATTED_SIZE_DECIMAL`]: crate::FormattedSize::FORMATTED_SIZE_DECIMAL

**Methods:**

- `to_lexical`: Serializer for a number-to-string conversion.



## lexical_core::ToLexicalWithOptions

*Trait*

Trait for numerical types that can be serialized to bytes with custom
options.

To determine the number of bytes required to serialize a value to
string, check the associated constants from a required trait:
- [`FORMATTED_SIZE`]: The number of bytes required for any number for any
  radix, that is, `2` to `36`.
- [`FORMATTED_SIZE_DECIMAL`]: The number of bytes required for decimal (base
  10) numbers.

The [`Options`][Self::Options] type specifies the configurable options to provide.

[`FORMATTED_SIZE`]: crate::FormattedSize::FORMATTED_SIZE
[`FORMATTED_SIZE_DECIMAL`]: crate::FormattedSize::FORMATTED_SIZE_DECIMAL

**Methods:**

- `Options`: Custom formatting options for writing a number.
- `to_lexical_with_options`: Serializer for a number-to-string conversion.



## lexical_core::parse

*Function*

Parse complete number from string.

This method parses the entire string, returning an error if
any invalid digits are found during parsing.

* `bytes`   - Byte slice containing a numeric string.

# Examples

```
# #[cfg(feature = "parse-floats")] {
let string = "3.14159265359";
let result = lexical_core::parse::<f32>(string.as_bytes());
assert_eq!(result, Ok(3.14159265359_f32));
# }
```

```rust
fn parse<N>(bytes: &[u8]) -> Result<N>
```



## lexical_core::parse_partial

*Function*

Parse partial number from string.

This method parses until an invalid digit is found (or the end
of the string), returning the number of processed digits
and the parsed value until that point.

* `bytes`   - Byte slice containing a numeric string.

# Examples

```
# #[cfg(feature = "parse-floats")] {
let string = "3.14159265359 hello";
let result = lexical_core::parse_partial::<f32>(string.as_bytes());
assert_eq!(result, Ok((3.14159265359_f32, 13)));
# }
```

```rust
fn parse_partial<N>(bytes: &[u8]) -> Result<(N, usize)>
```



## lexical_core::parse_partial_with_options

*Function*

Parse partial number from string with custom parsing options.

This method parses until an invalid digit is found (or the end
of the string), returning the number of processed digits
and the parsed value until that point.

* `FORMAT`  - Packed struct containing the number format.
* `bytes`   - Byte slice containing a numeric string.
* `options` - Options to customize number parsing.

# Examples

```
# #[cfg(all(feature = "parse-floats", feature = "format"))] {
const JSON: u128 = lexical_core::format::JSON;
const OPTIONS: lexical_core::ParseFloatOptions = lexical_core::ParseFloatOptions::new();
let string = "3.14159265359 hello";
let result = lexical_core::parse_partial_with_options::<f32, JSON>(string.as_bytes(), &OPTIONS);
assert_eq!(result, Ok((3.14159265359_f32, 13)));
# }
```

```rust
fn parse_partial_with_options<N, const FORMAT>(bytes: &[u8], options: &<N as >::Options) -> Result<(N, usize)>
```



## lexical_core::parse_with_options

*Function*

Parse complete number from string with custom parsing options.

This method parses the entire string, returning an error if
any invalid digits are found during parsing.

* `FORMAT`  - Packed struct containing the number format.
* `bytes`   - Byte slice containing a numeric string.
* `options` - Options to customize number parsing.

# Examples

```
# #[cfg(all(feature = "parse-floats", feature = "format"))] {
const JSON: u128 = lexical_core::format::JSON;
const OPTIONS: lexical_core::ParseFloatOptions = lexical_core::ParseFloatOptions::new();
let string = "3.14159265359";
let result = lexical_core::parse_with_options::<f32, JSON>(string.as_bytes(), &OPTIONS);
assert_eq!(result, Ok(3.14159265359_f32));
# }
```

```rust
fn parse_with_options<N, const FORMAT>(bytes: &[u8], options: &<N as >::Options) -> Result<N>
```



## lexical_core::write

*Function*

Write number to string.

Returns a subslice of the input buffer containing the written bytes,
starting from the same address in memory as the input slice.

* `value`   - Number to serialize.
* `bytes`   - Buffer to write number to.

# Panics

Panics if the buffer may not be large enough to hold the serialized
number. In order to ensure the function will not panic, provide a
buffer with at least `{integer}::FORMATTED_SIZE` elements.

# Examples

```
# #[cfg(feature = "write-floats")] {
// import `BUFFER_SIZE` to get the maximum bytes written by the number.
use lexical_core::BUFFER_SIZE;

let mut buffer = [0u8; BUFFER_SIZE];
let float = 3.14159265359_f32;

lexical_core::write(float, &mut buffer);

assert_eq!(&buffer[0..9], b"3.1415927");
# }
```

This will panic, because the buffer is not large enough:

```should_panic
# #[cfg(feature = "write-floats")] {
// note: the buffer is only one byte large
let mut buffer = [0u8; 1];
let float = 3.14159265359_f32;

lexical_core::write(float, &mut buffer);
# }
# #[cfg(not(feature = "write-floats"))] {
#     panic!("");
# }
```

```rust
fn write<N>(n: N, bytes: & mut [u8]) -> & mut [u8]
```



## lexical_core::write_with_options

*Function*

Write number to string with custom options.

Returns a subslice of the input buffer containing the written bytes,
starting from the same address in memory as the input slice.

* `FORMAT`  - Packed struct containing the number format.
* `value`   - Number to serialize.
* `bytes`   - Buffer to write number to.
* `options` - Options to customize number parsing.

# Panics

Panics if the buffer may not be large enough to hold the serialized
number. In order to ensure the function will not panic, provide a
buffer with at least `{integer}::FORMATTED_SIZE` elements. If you
are using custom digit precision control or exponent break points
for writing floats, these constants may be insufficient to store
the serialized number, and up to 1200 bytes may be required with
radix support.

If the provided `FORMAT` is not valid, the function may panic. Please
ensure `is_valid()` is called prior to using the format, or checking
its validity using a static assertion.

# Examples

```
# #[cfg(feature = "write-floats")] {
// import `BUFFER_SIZE` to get the maximum bytes written by the number.
use lexical_core::BUFFER_SIZE;

let mut buffer = [0u8; BUFFER_SIZE];
let float = 3.14159265359_f32;

const FORMAT: u128 = lexical_core::format::STANDARD;
const OPTIONS: lexical_core::WriteFloatOptions = lexical_core::WriteFloatOptions::new();
lexical_core::write_with_options::<_, FORMAT>(float, &mut buffer, &OPTIONS);

assert_eq!(&buffer[0..9], b"3.1415927");
# }
```

This will panic, because the buffer is not large enough:

```should_panic
# #[cfg(feature = "write-floats")] {
// note: the buffer is only one byte large
let mut buffer = [0u8; 1];
let float = 3.14159265359_f32;

const FORMAT: u128 = lexical_core::format::STANDARD;
const OPTIONS: lexical_core::WriteFloatOptions = lexical_core::WriteFloatOptions::new();
lexical_core::write_with_options::<_, FORMAT>(float, &mut buffer, &OPTIONS);
# }
# #[cfg(not(feature = "write-floats"))] {
#     panic!("");
# }
```

```rust
fn write_with_options<'a, N, const FORMAT>(n: N, bytes: &'a  mut [u8], options: &<N as >::Options) -> &'a  mut [u8]
```



