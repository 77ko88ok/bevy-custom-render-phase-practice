**base64 > decode**

# Module: decode

## Contents

**Enums**

- [`DecodeError`](#decodeerror) - Errors that can occur while decoding.
- [`DecodeSliceError`](#decodesliceerror) - Errors that can occur while decoding into a slice.

**Functions**

- [`decode`](#decode) - Decode base64 using the [`STANDARD` engine](STANDARD).
- [`decode_engine`](#decode_engine) -  Decode from string reference as octets using the specified [Engine].
- [`decode_engine_slice`](#decode_engine_slice) - Decode the input into the provided output slice.
- [`decode_engine_vec`](#decode_engine_vec) - Decode from string reference as octets.
- [`decoded_len_estimate`](#decoded_len_estimate) - Returns a conservative estimate of the decoded size of `encoded_len` base64 symbols (rounded up

---

## base64::decode::DecodeError

*Enum*

Errors that can occur while decoding.

**Variants:**
- `InvalidByte(usize, u8)` - An invalid byte was found in the input. The offset and offending byte are provided.
- `InvalidLength(usize)` - The length of the input, as measured in valid base64 symbols, is invalid.
- `InvalidLastSymbol{ offset: usize, symbol: u8, symbol_value: u8 }` - The last non-padding input symbol's encoded 6 bits have nonzero bits that will be discarded.
- `InvalidPadding` - The nature of the padding was not as configured: absent or incorrect when it must be

**Traits:** Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## base64::decode::DecodeSliceError

*Enum*

Errors that can occur while decoding into a slice.

**Variants:**
- `DecodeError(DecodeError)` - A [`DecodeError`] occurred
- `OutputSliceTooSmall` - The provided slice is too small.

**Traits:** Eq

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> Option<&dyn error::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(e: DecodeError) -> Self`



## base64::decode::decode

*Function*

Decode base64 using the [`STANDARD` engine](STANDARD).

See [`Engine::decode`].

```rust
fn decode<T>(input: T) -> Result<alloc::vec::Vec<u8>, DecodeError>
```



## base64::decode::decode_engine

*Function*

 Decode from string reference as octets using the specified [Engine].

 See [`Engine::decode`].
Returns a `Result` containing a `Vec<u8>`.

```rust
fn decode_engine<E, T>(input: T, engine: &E) -> Result<alloc::vec::Vec<u8>, DecodeError>
```



## base64::decode::decode_engine_slice

*Function*

Decode the input into the provided output slice.

See [`Engine::decode_slice`].

```rust
fn decode_engine_slice<E, T>(input: T, output: & mut [u8], engine: &E) -> Result<usize, DecodeSliceError>
```



## base64::decode::decode_engine_vec

*Function*

Decode from string reference as octets.

See [`Engine::decode_vec`].

```rust
fn decode_engine_vec<E, T>(input: T, buffer: & mut alloc::vec::Vec<u8>, engine: &E) -> Result<(), DecodeError>
```



## base64::decode::decoded_len_estimate

*Function*

Returns a conservative estimate of the decoded size of `encoded_len` base64 symbols (rounded up
to the next group of 3 decoded bytes).

The resulting length will be a safe choice for the size of a decode buffer, but may have up to
2 trailing bytes that won't end up being needed.

# Examples

```
use base64::decoded_len_estimate;

assert_eq!(3, decoded_len_estimate(1));
assert_eq!(3, decoded_len_estimate(2));
assert_eq!(3, decoded_len_estimate(3));
assert_eq!(3, decoded_len_estimate(4));
// start of the next quad of encoded symbols
assert_eq!(6, decoded_len_estimate(5));
```

```rust
fn decoded_len_estimate(encoded_len: usize) -> usize
```



