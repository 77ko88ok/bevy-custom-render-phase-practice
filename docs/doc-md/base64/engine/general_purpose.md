**base64 > engine > general_purpose**

# Module: engine::general_purpose

## Contents

**Structs**

- [`GeneralPurpose`](#generalpurpose) - A general-purpose base64 engine.
- [`GeneralPurposeConfig`](#generalpurposeconfig) - Contains configuration parameters for base64 encoding and decoding.

**Constants**

- [`NO_PAD`](#no_pad) - Don't add padding when encoding, and require that there is no padding when decoding.
- [`NO_PAD_INDIFFERENT`](#no_pad_indifferent) - Don't add padding when encoding, and allow input with or without padding when decoding.
- [`PAD`](#pad) - Include padding bytes when encoding, and require that they be present when decoding.
- [`PAD_INDIFFERENT`](#pad_indifferent) - Include padding bytes when encoding, but allow input with or without padding when decoding.
- [`STANDARD`](#standard) - A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and [`PAD`] config.
- [`STANDARD_NO_PAD`](#standard_no_pad) - A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and [`NO_PAD`] config.
- [`STANDARD_NO_PAD_INDIFFERENT`](#standard_no_pad_indifferent) - A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and
- [`STANDARD_PAD_INDIFFERENT`](#standard_pad_indifferent) - A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and
- [`URL_SAFE`](#url_safe) - A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and [`PAD`] config.
- [`URL_SAFE_NO_PAD`](#url_safe_no_pad) - A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and [`NO_PAD`] config.
- [`URL_SAFE_NO_PAD_INDIFFERENT`](#url_safe_no_pad_indifferent) - A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and
- [`URL_SAFE_PAD_INDIFFERENT`](#url_safe_pad_indifferent) - A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and

**Type Aliases**

- [`Scalar`](#scalar) - A purely scalar base64 engine that never uses hardware-specific vector instructions.

---

## base64::engine::general_purpose::GeneralPurpose

*Struct*

A general-purpose base64 engine.

- It uses no vector CPU instructions, so it will work on any system. For a version that uses
  SIMD where available, see the SIMD engines behind the `simd-unsafe` feature.
- It is reasonably fast (~2-3GiB/s).
- It is not constant-time, though, so it is vulnerable to timing side-channel attacks. For loading cryptographic keys, etc, it is suggested to use the forthcoming constant-time implementation.

**Methods:**

- `fn new(alphabet: &Alphabet, config: GeneralPurposeConfig) -> Self` - Create a `GeneralPurpose` engine from an [Alphabet].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Engine**
  - `fn config(self: &Self) -> &<Self as >::Config`
  - `fn padding(self: &Self) -> Symbol`



## base64::engine::general_purpose::GeneralPurposeConfig

*Struct*

Contains configuration parameters for base64 encoding and decoding.

```
# use base64::engine::GeneralPurposeConfig;
let config = GeneralPurposeConfig::new()
    .with_encode_padding(false);
    // further customize using `.with_*` methods as needed
```

The constants [PAD] and [`NO_PAD`] cover most use cases.

To specify the characters used, see [Alphabet].

**Methods:**

- `fn new() -> Self` - Create a new config with `padding` = `true`, `decode_allow_trailing_bits` = `false`, and
- `fn with_encode_padding(self: Self, padding: bool) -> Self` - Create a new config based on `self` with an updated `padding` setting.
- `fn with_decode_allow_trailing_bits(self: Self, allow: bool) -> Self` - Create a new config based on `self` with an updated `decode_allow_trailing_bits` setting.
- `fn with_decode_padding_mode(self: Self, mode: DecodePaddingMode) -> Self` - Create a new config based on `self` with an updated `decode_padding_mode` setting.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self` - Delegates to [`GeneralPurposeConfig::new`].
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Config**
  - `fn encode_padding(self: &Self) -> bool`



## base64::engine::general_purpose::NO_PAD

*Constant*: `GeneralPurposeConfig`

Don't add padding when encoding, and require that there is no padding when decoding.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::NO_PAD_INDIFFERENT

*Constant*: `GeneralPurposeConfig`

Don't add padding when encoding, and allow input with or without padding when decoding.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::PAD

*Constant*: `GeneralPurposeConfig`

Include padding bytes when encoding, and require that they be present when decoding.

Does not allow trailing bits when decoding.

This is the standard per the base64 RFC, but consider using [`NO_PAD`] or [`NO_PAD_INDIFFERENT`]
instead as padding serves little purpose in practice.



## base64::engine::general_purpose::PAD_INDIFFERENT

*Constant*: `GeneralPurposeConfig`

Include padding bytes when encoding, but allow input with or without padding when decoding.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::STANDARD

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and [`PAD`] config.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::STANDARD_NO_PAD

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and [`NO_PAD`] config.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::STANDARD_NO_PAD_INDIFFERENT

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and
[`NO_PAD_INDIFFERENT`] config.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::STANDARD_PAD_INDIFFERENT

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::STANDARD`] base64 alphabet and
[`PAD_INDIFFERENT`] config.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::Scalar

*Type Alias*: `GeneralPurpose`

A purely scalar base64 engine that never uses hardware-specific vector instructions.

This is an alias for [`GeneralPurpose`], giving an explicit name for callers who want to
guarantee a scalar-only implementation.



## base64::engine::general_purpose::URL_SAFE

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and [`PAD`] config.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::URL_SAFE_NO_PAD

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and [`NO_PAD`] config.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::URL_SAFE_NO_PAD_INDIFFERENT

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and
[`NO_PAD_INDIFFERENT`] config.

Does not allow trailing bits when decoding.



## base64::engine::general_purpose::URL_SAFE_PAD_INDIFFERENT

*Constant*: `GeneralPurpose`

A [`GeneralPurpose`] engine using the [`alphabet::URL_SAFE`] base64 alphabet and
[`PAD_INDIFFERENT`] config.

Does not allow trailing bits when decoding.



