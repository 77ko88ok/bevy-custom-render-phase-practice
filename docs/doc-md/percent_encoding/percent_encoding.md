**percent_encoding**

# Module: percent_encoding

## Contents

**Structs**

- [`PercentDecode`](#percentdecode) - The return type of [`percent_decode`].
- [`PercentEncode`](#percentencode) - The return type of [`percent_encode`] and [`utf8_percent_encode`].

**Functions**

- [`percent_decode`](#percent_decode) - Percent-decode the given bytes.
- [`percent_decode_str`](#percent_decode_str) - Percent-decode the given string.
- [`percent_encode`](#percent_encode) - Percent-encode the given bytes with the given set.
- [`percent_encode_byte`](#percent_encode_byte) - Return the percent-encoding of the given byte.
- [`utf8_percent_encode`](#utf8_percent_encode) - Percent-encode the UTF-8 encoding of the given string.

---

## percent_encoding::PercentDecode

*Struct*

The return type of [`percent_decode`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn decode_utf8(self: Self) -> Result<Cow<'a, str>, str::Utf8Error>` - Decode the result of percent-decoding as UTF-8.
- `fn decode_utf8_lossy(self: Self) -> Cow<'a, str>` - Decode the result of percent-decoding as UTF-8, lossily.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<u8>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## percent_encoding::PercentEncode

*Struct*

The return type of [`percent_encode`] and [`utf8_percent_encode`].

**Generic Parameters:**
- 'a

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a str>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## percent_encoding::percent_decode

*Function*

Percent-decode the given bytes.

<https://url.spec.whatwg.org/#percent-decode>

Any sequence of `%` followed by two hexadecimal digits is decoded.
The return type:

* Implements `Into<Cow<u8>>` borrowing `input` when it contains no percent-encoded sequence,
* Implements `Iterator<Item = u8>` and therefore has a `.collect::<Vec<u8>>()` method,
* Has `decode_utf8()` and `decode_utf8_lossy()` methods.

# Examples

```
use percent_encoding::percent_decode;

assert_eq!(percent_decode(b"foo%20bar%3f").decode_utf8().unwrap(), "foo bar?");
```

```rust
fn percent_decode(input: &[u8]) -> PercentDecode
```



## percent_encoding::percent_decode_str

*Function*

Percent-decode the given string.

<https://url.spec.whatwg.org/#string-percent-decode>

See [`percent_decode`] regarding the return type.

```rust
fn percent_decode_str(input: &str) -> PercentDecode
```



## percent_encoding::percent_encode

*Function*

Percent-encode the given bytes with the given set.

Non-ASCII bytes and bytes in `ascii_set` are encoded.

The return type:

* Implements `Iterator<Item = &str>` and therefore has a `.collect::<String>()` method,
* Implements `Display` and therefore has a `.to_string()` method,
* Implements `Into<Cow<str>>` borrowing `input` when none of its bytes are encoded.

# Examples

```
use percent_encoding::{percent_encode, NON_ALPHANUMERIC};

assert_eq!(percent_encode(b"foo bar?", NON_ALPHANUMERIC).to_string(), "foo%20bar%3F");
```

```rust
fn percent_encode<'a>(input: &'a [u8], ascii_set: &'static AsciiSet) -> PercentEncode<'a>
```



## percent_encoding::percent_encode_byte

*Function*

Return the percent-encoding of the given byte.

This is unconditional, unlike `percent_encode()` which has an `AsciiSet` parameter.

# Examples

```
use percent_encoding::percent_encode_byte;

assert_eq!("foo bar".bytes().map(percent_encode_byte).collect::<String>(),
           "%66%6F%6F%20%62%61%72");
```

```rust
fn percent_encode_byte(byte: u8) -> &'static str
```



## percent_encoding::utf8_percent_encode

*Function*

Percent-encode the UTF-8 encoding of the given string.

See [`percent_encode`] regarding the return type.

# Examples

```
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

assert_eq!(utf8_percent_encode("foo bar?", NON_ALPHANUMERIC).to_string(), "foo%20bar%3F");
```

```rust
fn utf8_percent_encode<'a>(input: &'a str, ascii_set: &'static AsciiSet) -> PercentEncode<'a>
```



