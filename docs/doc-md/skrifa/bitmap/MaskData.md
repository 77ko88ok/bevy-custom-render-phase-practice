**skrifa > bitmap > MaskData**

# Module: bitmap::MaskData

## Contents

**Functions**

- [`decode`](#decode) - Decodes the raw packed bitmap data into 8-bit-per-pixel values.
- [`decode_to_slice`](#decode_to_slice) - Decodes the raw packed bitmap data into 8-bit-per-pixel values,

---

## skrifa::bitmap::MaskData::decode

*Function*

Decodes the raw packed bitmap data into 8-bit-per-pixel values.

Returns a `Vec<u8>` of `width * height` bytes, with each pixel
value scaled to the 0–255 range.

```rust
fn decode(self: &Self, width: u32, height: u32) -> Result<Vec<u8>, MaskDataDecodeError>
```



## skrifa::bitmap::MaskData::decode_to_slice

*Function*

Decodes the raw packed bitmap data into 8-bit-per-pixel values,
writing the result into the provided buffer.

The buffer must be at least `width * height` bytes long. Each pixel
value is scaled to the 0–255 range.

```rust
fn decode_to_slice(self: &Self, width: u32, height: u32, dst: & mut [u8]) -> Result<(), MaskDataDecodeError>
```



