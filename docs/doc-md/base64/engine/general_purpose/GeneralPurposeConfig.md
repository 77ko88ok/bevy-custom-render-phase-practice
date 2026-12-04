**base64 > engine > general_purpose > GeneralPurposeConfig**

# Module: engine::general_purpose::GeneralPurposeConfig

## Contents

**Functions**

- [`new`](#new) - Create a new config with `padding` = `true`, `decode_allow_trailing_bits` = `false`, and
- [`with_decode_allow_trailing_bits`](#with_decode_allow_trailing_bits) - Create a new config based on `self` with an updated `decode_allow_trailing_bits` setting.

---

## base64::engine::general_purpose::GeneralPurposeConfig::new

*Function*

Create a new config with `padding` = `true`, `decode_allow_trailing_bits` = `false`, and
`decode_padding_mode = DecodePaddingMode::RequireCanonicalPadding`.

This probably matches most people's expectations, but consider disabling padding to save
a few bytes unless you specifically need it for compatibility with some legacy system.

```rust
fn new() -> Self
```



## base64::engine::general_purpose::GeneralPurposeConfig::with_decode_allow_trailing_bits

*Function*

Create a new config based on `self` with an updated `decode_allow_trailing_bits` setting.

Most users will not need to configure this. It's useful if you need to decode base64
produced by a buggy encoder that has bits set in the unused space on the last base64
character as per [forgiving-base64 decode](https://infra.spec.whatwg.org/#forgiving-base64-decode).
If invalid trailing bits are present and this is `true`, those bits will
be silently ignored, else `DecodeError::InvalidLastSymbol` will be emitted.

```rust
fn with_decode_allow_trailing_bits(self: Self, allow: bool) -> Self
```



