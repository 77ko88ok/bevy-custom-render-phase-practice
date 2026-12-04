**png > decoder**

# Module: decoder

## Contents

**Structs**

- [`Decoder`](#decoder) - PNG Decoder
- [`InterlacedRow`](#interlacedrow) - A row of data with interlace information attached.
- [`Limits`](#limits) - Limits on the resources the `Decoder` is allowed too use
- [`OutputInfo`](#outputinfo) - Output info.
- [`Reader`](#reader) - PNG reader (mostly high-level interface)
- [`Row`](#row) - A row of data without interlace information.

---

## png::decoder::Decoder

*Struct*

PNG Decoder

**Generic Parameters:**
- R

**Methods:**

- `fn new(r: R) -> Decoder<R>` - Create a new decoder configuration with default limits.
- `fn new_with_limits(r: R, limits: Limits) -> Decoder<R>` - Create a new decoder configuration with custom limits.
- `fn new_with_options(r: R, decode_options: DecodeOptions) -> Decoder<R>` - Create a new decoder configuration with custom [`DecodeOptions`].
- `fn set_limits(self: & mut Self, limits: Limits)` - Limit resource usage.
- `fn read_header_info(self: & mut Self) -> Result<&Info<'static>, DecodingError>` - Read the PNG header and return the information contained within.
- `fn read_info(self: Self) -> Result<Reader<R>, DecodingError>` - Reads all meta data until the first IDAT chunk
- `fn set_transformations(self: & mut Self, transform: Transformations)` - Set the allowed and performed transformations.
- `fn set_ignore_text_chunk(self: & mut Self, ignore_text_chunk: bool)` - Set the decoder to ignore all text chunks while parsing.
- `fn set_ignore_iccp_chunk(self: & mut Self, ignore_iccp_chunk: bool)` - Set the decoder to ignore iccp chunks while parsing.
- `fn ignore_checksums(self: & mut Self, ignore_checksums: bool)` - Set the decoder to ignore and not verify the Adler-32 checksum



## png::decoder::InterlacedRow

*Struct*

A row of data with interlace information attached.

**Generic Parameters:**
- 'data

**Methods:**

- `fn data(self: &Self) -> &'data [u8]`
- `fn interlace(self: &Self) -> &InterlaceInfo`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::decoder::Limits

*Struct*

Limits on the resources the `Decoder` is allowed too use

**Fields:**
- `bytes: usize` - maximum number of bytes the decoder is allowed to allocate, default is 64Mib

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Limits`



## png::decoder::OutputInfo

*Struct*

Output info.

This describes one particular frame of the image that was written into the output buffer.

**Fields:**
- `width: u32` - The pixel width of this frame.
- `height: u32` - The pixel height of this frame.
- `color_type: crate::common::ColorType` - The chosen output color type.
- `bit_depth: crate::common::BitDepth` - The chosen output bit depth.
- `line_size: usize` - The byte count of each scan line in the image.

**Methods:**

- `fn buffer_size(self: &Self) -> usize` - Returns the size needed to hold a decoded frame

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## png::decoder::Reader

*Struct*

PNG reader (mostly high-level interface)

Provides a high level that iterates over lines or whole images.

**Generic Parameters:**
- R

**Methods:**

- `fn next_frame_info(self: & mut Self) -> Result<&FrameControl, DecodingError>` - Advances to the start of the next animation frame and
- `fn info(self: &Self) -> &Info<'static>` - Get information on the image.
- `fn next_frame(self: & mut Self, buf: & mut [u8]) -> Result<OutputInfo, DecodingError>` - Decodes the next frame into `buf`.
- `fn next_row(self: & mut Self) -> Result<Option<Row>, DecodingError>` - Returns the next processed row of the image (discarding [`InterlaceInfo`]).
- `fn next_interlaced_row(self: & mut Self) -> Result<Option<InterlacedRow>, DecodingError>` - Returns the next processed row of the image.
- `fn read_row(self: & mut Self, output_buffer: & mut [u8]) -> Result<Option<InterlaceInfo>, DecodingError>` - Reads the next row of the image into the provided `output_buffer`.
- `fn finish(self: & mut Self) -> Result<(), DecodingError>` - Read the rest of the image and chunks and finish up, including text chunks or others
- `fn output_color_type(self: &Self) -> (ColorType, BitDepth)` - Returns the color type and the number of bits per sample
- `fn output_buffer_size(self: &Self) -> Option<usize>` - Return the number of bytes required to hold a deinterlaced image frame that is decoded
- `fn output_line_size(self: &Self, width: u32) -> Option<usize>` - Returns the number of bytes required to hold a deinterlaced row.



## png::decoder::Row

*Struct*

A row of data without interlace information.

**Generic Parameters:**
- 'data



