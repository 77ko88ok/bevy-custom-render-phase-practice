**png > decoder > stream**

# Module: decoder::stream

## Contents

**Structs**

- [`DecodeOptions`](#decodeoptions) - Decoder configuration options
- [`FormatError`](#formaterror)
- [`StreamingDecoder`](#streamingdecoder) - PNG StreamingDecoder (low-level interface)

**Enums**

- [`Decoded`](#decoded) - Result of the decoding process
- [`DecodingError`](#decodingerror) - Any kind of error during PNG decoding.

---

## png::decoder::stream::DecodeOptions

*Struct*

Decoder configuration options

**Methods:**

- `fn set_ignore_adler32(self: & mut Self, ignore_adler32: bool)` - When set, the decoder will not compute and verify the Adler-32 checksum.
- `fn set_ignore_crc(self: & mut Self, ignore_crc: bool)` - When set, the decoder will not compute and verify the CRC code.
- `fn set_ignore_checksums(self: & mut Self, ignore_checksums: bool)` - Flag to ignore computing and verifying the Adler-32 checksum and CRC
- `fn set_ignore_text_chunk(self: & mut Self, ignore_text_chunk: bool)` - Ignore text chunks while decoding.
- `fn set_ignore_iccp_chunk(self: & mut Self, ignore_iccp_chunk: bool)` - Ignore ICCP chunks while decoding.
- `fn set_skip_ancillary_crc_failures(self: & mut Self, skip_ancillary_crc_failures: bool)` - Ignore ancillary chunks if CRC fails

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## png::decoder::stream::Decoded

*Enum*

Result of the decoding process

**Variants:**
- `Nothing` - Nothing decoded yet
- `ChunkBegin(u32, crate::chunk::ChunkType)` - A chunk header (length and type fields) has been read.
- `ChunkComplete(crate::chunk::ChunkType)` - Chunk has been read successfully.
- `BadAncillaryChunk(crate::chunk::ChunkType)` - An ancillary chunk has been read but it was in the wrong place, had corrupt contents, or had
- `SkippedAncillaryChunk(crate::chunk::ChunkType)` - Skipped an ancillary chunk because it was unrecognized or the decoder was configured to skip
- `ImageData` - Decoded raw image data.
- `ImageDataFlushed` - The last of a consecutive chunk of IDAT was done.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::decoder::stream::DecodingError

*Enum*

Any kind of error during PNG decoding.

This enumeration provides a very rough analysis on the origin of the failure. That is, each
variant corresponds to one kind of actor causing the error. It should not be understood as a
direct blame but can inform the search for a root cause or if such a search is required.

**Variants:**
- `IoError(io::Error)` - An error in IO of the underlying reader.
- `Format(FormatError)` - The input image was not a valid PNG.
- `Parameter(crate::common::ParameterError)` - An interface was used incorrectly.
- `LimitsExceeded` - The image would have required exceeding the limits configured with the decoder.

**Trait Implementations:**

- **From**
  - `fn from(err: io::Error) -> DecodingError`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn cause(self: &Self) -> Option<&dyn error::Error>`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> Result<(), fmt::Error>`



## png::decoder::stream::FormatError

*Struct*



## png::decoder::stream::StreamingDecoder

*Struct*

PNG StreamingDecoder (low-level interface)

By default, the decoder does not verify Adler-32 checksum computation. To
enable checksum verification, set it with [`StreamingDecoder::set_ignore_adler32`]
before starting decompression.

**Methods:**

- `fn new() -> StreamingDecoder` - Creates a new StreamingDecoder
- `fn new_with_options(decode_options: DecodeOptions) -> StreamingDecoder`
- `fn reset(self: & mut Self)` - Resets the StreamingDecoder
- `fn info(self: &Self) -> Option<&Info<'static>>` - Provides access to the inner `info` field
- `fn set_ignore_text_chunk(self: & mut Self, ignore_text_chunk: bool)`
- `fn set_ignore_iccp_chunk(self: & mut Self, ignore_iccp_chunk: bool)`
- `fn ignore_adler32(self: &Self) -> bool` - Return whether the decoder is set to ignore the Adler-32 checksum.
- `fn set_ignore_adler32(self: & mut Self, ignore_adler32: bool) -> bool` - Set whether to compute and verify the Adler-32 checksum during
- `fn set_ignore_crc(self: & mut Self, ignore_crc: bool)` - Set whether to compute and verify the Adler-32 checksum during
- `fn set_skip_ancillary_crc_failures(self: & mut Self, skip_ancillary_crc_failures: bool)` - Ignore ancillary chunks if CRC fails
- `fn update(self: & mut Self, buf: &[u8], image_data: Option<& mut UnfilterBuf>) -> Result<(usize, Decoded), DecodingError>` - Low level StreamingDecoder interface.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



