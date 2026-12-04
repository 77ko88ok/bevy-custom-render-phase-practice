**ktx2**

# Module: ktx2

## Contents

**Modules**

- [`dfd`](#dfd) - Data Format Descriptor (DFD) for KTX2 textures.

**Structs**

- [`Header`](#header) - Container-level metadata (dimensions, format, layout) from the 80-byte KTX2 file header.
- [`Index`](#index) - Byte offsets and lengths (from start of file) for the DFD, KVD, and SGD sections.
- [`KeyValueDataIterator`](#keyvaluedataiterator) - Iterator over KTX2 key/value metadata pairs.
- [`Level`](#level) - A single mip level's data, returned by [`Reader::levels`].
- [`LevelIndex`](#levelindex) - Offsets dictating the location of a [`Level`] within a file.
- [`Reader`](#reader) - Parses and validates a KTX2 texture container from an in-memory buffer.

**Constants**

- [`MAGIC`](#magic) - 12-byte file identifier: `«KTX 20»\r\n\x1A\n`. Must appear at offset 0.

---

## ktx2::Header

*Struct*

Container-level metadata (dimensions, format, layout) from the 80-byte KTX2 file header.

**Fields:**
- `format: Option<Format>` - Vulkan `VkFormat` enum value. `None` means `VK_FORMAT_UNDEFINED`,
- `type_size: u32` - Size in bytes of the data type used for GPU upload, for endian conversion
- `pixel_width: u32` - Texture width in texels. Always non-zero.
- `pixel_height: u32` - Texture height in texels. `0` for 1D textures.
- `pixel_depth: u32` - Texture depth in texels. `0` for non-3D textures.
- `layer_count: u32` - Number of array layers. `0` means a non-array texture (1 implicit
- `face_count: u32` - Number of cubemap faces. `6` for cubemaps, `1` otherwise.
- `level_count: u32` - Number of mip levels. `0` means the full mip chain should be
- `supercompression_scheme: Option<SupercompressionScheme>` - Compression applied to mip level data. `None` means uncompressed.
- `index: Index` - Raw byte offsets/lengths for the DFD, KVD, and SGD sections.

**Methods:**

- `fn from_bytes(data: &[u8; 80]) -> Result<Self, ParseError>` - Decode a header from exactly 80 bytes. Validates the magic bytes and
- `fn as_bytes(self: &Self) -> [u8; 80]` - Serialize this header back to 80 bytes (including magic).

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## ktx2::Index

*Struct*

Byte offsets and lengths (from start of file) for the DFD, KVD, and SGD sections.

You typically don't need these directly — use [`Reader::dfd_blocks`],
[`Reader::key_value_data`], and [`Reader::supercompression_global_data`] instead.

**Fields:**
- `dfd_byte_offset: u32` - Byte offset of the Data Format Descriptor section.
- `dfd_byte_length: u32` - Byte length of the Data Format Descriptor section.
- `kvd_byte_offset: u32` - Byte offset of the Key/Value Data section.
- `kvd_byte_length: u32` - Byte length of the Key/Value Data section. `0` if absent.
- `sgd_byte_offset: u64` - Byte offset of the Supercompression Global Data section.
- `sgd_byte_length: u64` - Byte length of the Supercompression Global Data section. `0` if absent.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## ktx2::KeyValueDataIterator

*Struct*

Iterator over KTX2 key/value metadata pairs.

Each item is `(key, value)` where `key` is a UTF-8 string and `value` is
raw bytes (often UTF-8, but not guaranteed). Malformed entries are silently
skipped. Prefer [`Reader::key_value_data`] over constructing this directly.

**Generic Parameters:**
- 'data

**Methods:**

- `fn new(data: &'data [u8]) -> Self` - Create a new iterator from the raw key/value data section bytes.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## ktx2::Level

*Struct*

A single mip level's data, returned by [`Reader::levels`].

If [`Header::supercompression_scheme`] is `Some`, `data` is still
compressed — decompress it (e.g. via zstd/zlib) before interpreting
the texels according to [`Header::format`].

**Generic Parameters:**
- 'a

**Fields:**
- `data: &'a [u8]` - Raw (possibly supercompressed) bytes for this mip level.
- `uncompressed_byte_length: u64` - Size of `data` after decompression. Equals `data.len()` when no



## ktx2::LevelIndex

*Struct*

Offsets dictating the location of a [`Level`] within a file.

This is mainly useful for writing or low-level manipulation. Prefer [`Reader::levels`] for data access.

**Fields:**
- `byte_offset: u64` - Byte offset from the start of the file to this level's data.
- `byte_length: u64` - Byte length of the (possibly supercompressed) level data.
- `uncompressed_byte_length: u64` - Byte length after decompression. `0` for BasisLZ.

**Methods:**

- `fn from_bytes(data: &[u8; 24]) -> Self` - Decode a level index entry from 24 little-endian bytes.
- `fn as_bytes(self: &Self) -> [u8; 24]` - Serialize this entry back to 24 little-endian bytes.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## ktx2::MAGIC

*Constant*: `[u8; 12]`

12-byte file identifier: `«KTX 20»\r\n\x1A\n`. Must appear at offset 0.



## ktx2::Reader

*Struct*

Parses and validates a KTX2 texture container from an in-memory buffer.

All validation (magic bytes, bounds checks, DFD integrity, level index) is
performed eagerly in [`Reader::new`]. Subsequent accessors are infallible.

`Data` can be any type that derefs to `[u8]` — `&[u8]`, `Vec<u8>`,
`Arc<[u8]>`, etc.

**Generic Parameters:**
- Data

**Methods:**

- `fn new(input: Data) -> Result<Self, ParseError>` - Parse and validate a KTX2 buffer.
- `fn data(self: &Self) -> &[u8]` - The raw KTX2 file bytes backing this reader.
- `fn header(self: &Self) -> Header` - Container-level metadata (dimensions, format, compression, etc.).
- `fn color_primaries(self: &Self) -> Option<ColorPrimaries>` - The color primaries used by this image (e.g. BT.709, BT.2020, etc.).
- `fn transfer_function(self: &Self) -> Option<TransferFunction>` - The transfer function used by this image (e.g. Linear, sRGB, PQ, etc.).
- `fn color_model(self: &Self) -> Option<ColorModel>` - The color model used by this image (e.g. RGB, YUV, etc.). Note
- `fn is_alpha_premultiplied(self: &Self) -> Option<bool>` - The alpha premuliplication state of the image. `true` if the RGB channels
- `fn writer(self: &Self) -> Option<&str>` - The program used to write this file, if specified by this file.
- `fn levels(self: &Self) -> impl Trait` - Iterator over the texture's mip levels, ordered largest to smallest
- `fn supercompression_global_data(self: &Self) -> &[u8]` - Supercompression Global Data (SGD) section. Currently only used by
- `fn dfd_blocks(self: &Self) -> &[dfd::Block]` - The Data Format Descriptor blocks. Most KTX2 files contain exactly
- `fn basic_dfd(self: &Self) -> Option<&dfd::Basic>` - The first [`dfd::Basic`] block, if present.
- `fn key_value_data(self: &Self) -> KeyValueDataIterator` - Iterator over key/value metadata pairs. Keys are UTF-8 strings;



## Module: dfd

Data Format Descriptor (DFD) for KTX2 textures.

Each ktx2 file contains an abstract definition of the data format of the texture data,
called the [Data Format Descriptor (DFD)][dfd-spec]). The specification for the DFD is a separate
Khronos standard, and is not specific to KTX2.

Most of the DFD's data is relatively esoteric, but it is required by the KTX2 specification,
and contains information like [`ColorModel`], [`ColorPrimaries`], and [`TransferFunction`] that
may be useful to applications.

# Structure

A DFD contains one or more [`Block`]s. Each block has a [`BlockHeader`], which describes what type of block it is,
and a data blob. The most common block type in KTX2 is the [`Basic`] block which contains information about
texture-like data formats.

[dfd-spec]: https://registry.khronos.org/DataFormat/specs/1.4/dataformat.1.4.inline.html



