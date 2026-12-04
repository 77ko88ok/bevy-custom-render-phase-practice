**base64 > encode**

# Module: encode

## Contents

**Enums**

- [`EncodeSliceError`](#encodesliceerror) - Errors that can occur while encoding into a slice.

**Functions**

- [`encode`](#encode) - Encode arbitrary octets as base64 using the [`STANDARD` engine](STANDARD).
- [`encode_engine`](#encode_engine) - Encode arbitrary octets as base64 using the provided `Engine` into a new `String`.
- [`encode_engine_slice`](#encode_engine_slice) - Encode arbitrary octets as base64 into a supplied slice.
- [`encode_engine_string`](#encode_engine_string) - Encode arbitrary octets as base64 into a supplied `String`.
- [`encoded_len`](#encoded_len) - Calculate the base64 encoded length for a given input length, optionally including any

---

## base64::encode::EncodeSliceError

*Enum*

Errors that can occur while encoding into a slice.

**Variants:**
- `OutputSliceTooSmall` - The provided slice is too small.

**Traits:** Error, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## base64::encode::encode

*Function*

Encode arbitrary octets as base64 using the [`STANDARD` engine](STANDARD).

See [`Engine::encode`].

```rust
fn encode<T>(input: T) -> alloc::string::String
```



## base64::encode::encode_engine

*Function*

Encode arbitrary octets as base64 using the provided `Engine` into a new `String`.

 See [`Engine::encode`].

```rust
fn encode_engine<E, T>(input: T, engine: &E) -> alloc::string::String
```



## base64::encode::encode_engine_slice

*Function*

Encode arbitrary octets as base64 into a supplied slice.

See [`Engine::encode_slice`].

```rust
fn encode_engine_slice<E, T>(input: T, output_buf: & mut [u8], engine: &E) -> Result<usize, EncodeSliceError>
```



## base64::encode::encode_engine_string

*Function*

Encode arbitrary octets as base64 into a supplied `String`.

 See [`Engine::encode_string`].

```rust
fn encode_engine_string<E, T>(input: T, output_buf: & mut alloc::string::String, engine: &E)
```



## base64::encode::encoded_len

*Function*

Calculate the base64 encoded length for a given input length, optionally including any
appropriate padding bytes.

Returns `None` if the encoded length can't be represented in `usize`. This will happen for
input lengths in approximately the top quarter of the range of `usize`.

```rust
fn encoded_len(bytes_len: usize, padding: bool) -> Option<usize>
```



