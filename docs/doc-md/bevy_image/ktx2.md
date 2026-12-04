**bevy_image > ktx2**

# Module: ktx2

## Contents

**Functions**

- [`ktx2_buffer_to_image`](#ktx2_buffer_to_image) - Converts KTX2 bytes to a bevy [`Image`] using the given compressed format support.
- [`ktx2_dfd_header_to_texture_format`](#ktx2_dfd_header_to_texture_format) - Reads the [`TextureFormat`] from a KTX2 data format descriptor header.
- [`ktx2_format_to_texture_format`](#ktx2_format_to_texture_format) - Converts a KTX2 texture format identifier to a [`TextureFormat`].
- [`ktx2_get_texture_format`](#ktx2_get_texture_format) - Reads the [`TextureFormat`] from a [`ktx2::Reader`].

---

## bevy_image::ktx2::ktx2_buffer_to_image

*Function*

Converts KTX2 bytes to a bevy [`Image`] using the given compressed format support.

# Errors

Returns an error if the provided buffer contained invalid data, decompression fails, or transcoding
of unsupported data formats fails.

```rust
fn ktx2_buffer_to_image(buffer: &[u8], supported_compressed_formats: super::CompressedImageFormats, is_srgb: bool) -> Result<super::Image, super::TextureError>
```



## bevy_image::ktx2::ktx2_dfd_header_to_texture_format

*Function*

Reads the [`TextureFormat`] from a KTX2 data format descriptor header.

# Errors

Returns an error for invalid or unsupported texture formats.

```rust
fn ktx2_dfd_header_to_texture_format(basic_data_format_descriptor: &ktx2::Basic, is_srgb: bool) -> Result<wgpu_types::TextureFormat, super::TextureError>
```



## bevy_image::ktx2::ktx2_format_to_texture_format

*Function*

Converts a KTX2 texture format identifier to a [`TextureFormat`].

# Errors

Returns an error for unsupported texture formats.

```rust
fn ktx2_format_to_texture_format(ktx2_format: ktx2::Format, is_srgb: bool) -> Result<wgpu_types::TextureFormat, super::TextureError>
```



## bevy_image::ktx2::ktx2_get_texture_format

*Function*

Reads the [`TextureFormat`] from a [`ktx2::Reader`].

# Errors

Returns an error for invalid KTX2 data, or unsupported texture formats.

```rust
fn ktx2_get_texture_format<Data>(ktx2: &ktx2::Reader<Data>, is_srgb: bool) -> Result<wgpu_types::TextureFormat, super::TextureError>
```



