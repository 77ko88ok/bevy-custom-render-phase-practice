**base64 > engine**

# Module: engine

## Contents

**Modules**

- [`general_purpose`](#general_purpose) - Provides the [`GeneralPurpose`] engine and associated config types.

**Structs**

- [`DecodeMetadata`](#decodemetadata) - Metadata about the result of a decode operation

**Enums**

- [`DecodePaddingMode`](#decodepaddingmode) - Controls how pad bytes are handled when decoding.

**Traits**

- [`Config`](#config) - The minimal level of configuration that engines must support.
- [`DecodeEstimate`](#decodeestimate) - The decode estimate used by an engine implementation. Users do not need to interact with this;
- [`Engine`](#engine) - An `Engine` provides low-level encoding and decoding operations that all other higher-level parts of the API use. Users of the library will generally not need to implement this.

---

## base64::engine::Config

*Trait*

The minimal level of configuration that engines must support.

**Methods:**

- `encode_padding`: Returns `true` if padding should be added after the encoded output.



## base64::engine::DecodeEstimate

*Trait*

The decode estimate used by an engine implementation. Users do not need to interact with this;
it is only for engine implementors.

Implementors may store relevant data here when constructing this to avoid having to calculate
them again during actual decoding.

**Methods:**

- `decoded_len_estimate`: Returns a conservative (err on the side of too big) estimate of the decoded length to use



## base64::engine::DecodeMetadata

*Struct*

Metadata about the result of a decode operation

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## base64::engine::DecodePaddingMode

*Enum*

Controls how pad bytes are handled when decoding.

Each [Engine] must support at least the behavior indicated by
[`DecodePaddingMode::RequireCanonical`], and may support other modes.

**Variants:**
- `Indifferent` - Canonical padding is allowed, but any fewer padding bytes than that is also allowed.
- `RequireCanonical` - Padding must be canonical (0, 1, or 2 `=` as needed to produce a 4 byte suffix).
- `RequireNone` - Padding must be absent -- for when you want predictable padding, without any wasted bytes.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## base64::engine::Engine

*Trait*

An `Engine` provides low-level encoding and decoding operations that all other higher-level parts of the API use. Users of the library will generally not need to implement this.

Different implementations offer different characteristics. The library currently ships with
[`GeneralPurpose`] that offers good speed and works on any CPU, with more choices
coming later, like a constant-time one when side channel resistance is called for, and vendor-specific vectorized ones for more speed.

See [`general_purpose::STANDARD_NO_PAD`] if you just want standard base64. Otherwise, when possible, it's
recommended to store the engine in a `const` so that references to it won't pose any lifetime
issues, and to avoid repeating the cost of engine setup.

Since almost nobody will need to implement `Engine`, docs for internal methods are hidden.

**Methods:**

- `Config`: The config type used by this engine
- `DecodeEstimate`: The decode estimate used by this engine
- `config`: Returns the config for this engine.
- `encode`: Encode arbitrary octets as base64 using the provided `Engine`.
- `encode_string`: Encode arbitrary octets as base64 into a supplied `String`.
- `encode_slice`: Encode arbitrary octets as base64 into a supplied slice.
- `decode`: Decode the input into a new `Vec`.
- `decode_vec`: Decode the `input` into the supplied `buffer`.
- `decode_slice`: Decode the input into the provided output slice.
- `decode_slice_unchecked`: Decode the input into the provided output slice.
- `padding`: Returns the symbol used for encode padding.



## Module: general_purpose

Provides the [`GeneralPurpose`] engine and associated config types.

See preconfigured engines like [`STANDARD_NO_PAD`] or [`STANDARD_NO_PAD_INDIFFERENT`].



