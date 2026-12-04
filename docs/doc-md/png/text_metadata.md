**png > text_metadata**

# Module: text_metadata

## Contents

**Structs**

- [`ITXtChunk`](#itxtchunk) - Struct encoding an iTXt chunk
- [`TEXtChunk`](#textchunk) - Struct representing a tEXt chunk
- [`ZTXtChunk`](#ztxtchunk) - Struct representing a zTXt chunk

**Traits**

- [`EncodableTextChunk`](#encodabletextchunk) - A generalized text chunk trait

**Constants**

- [`DECOMPRESSION_LIMIT`](#decompression_limit) - Default decompression limit for compressed text chunks.

---

## png::text_metadata::DECOMPRESSION_LIMIT

*Constant*: `usize`

Default decompression limit for compressed text chunks.



## png::text_metadata::EncodableTextChunk

*Trait*

A generalized text chunk trait

**Methods:**

- `encode`: Encode text chunk as `Vec<u8>` to a `Write`



## png::text_metadata::ITXtChunk

*Struct*

Struct encoding an iTXt chunk

**Fields:**
- `keyword: String` - The keyword field. This needs to be between 1-79 bytes when encoded as Latin-1.
- `compressed: bool` - Indicates whether the text will be (or was) compressed in the PNG.
- `language_tag: String` - A hyphen separated list of languages that the keyword is translated to. This is ASCII-7 encoded.
- `translated_keyword: String` - Translated keyword. This is UTF-8 encoded.

**Methods:**

- `fn new<impl Into<String>, impl Into<String>>(keyword: impl Trait, text: impl Trait) -> Self` - Constructs a new iTXt chunk. Leaves all but keyword and text to default values.
- `fn decompress_text(self: & mut Self) -> Result<(), DecodingError>` - Decompresses the inner text, mutating its own state. Can only handle decompressed text up to `DECOMPRESSION_LIMIT` bytes.
- `fn decompress_text_with_limit(self: & mut Self, limit: usize) -> Result<(), DecodingError>` - Decompresses the inner text, mutating its own state. Can only handle decompressed text up to `limit` bytes.
- `fn get_text(self: &Self) -> Result<String, DecodingError>` - Decompresses the inner text, and returns it as a `String`.
- `fn compress_text(self: & mut Self) -> Result<(), EncodingError>` - Compresses the inner text, mutating its own state.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **EncodableTextChunk**
  - `fn encode<W>(self: &Self, w: & mut W) -> Result<(), EncodingError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## png::text_metadata::TEXtChunk

*Struct*

Struct representing a tEXt chunk

**Fields:**
- `keyword: String` - Keyword field of the tEXt chunk. Needs to be between 1-79 bytes when encoded as Latin-1.
- `text: String` - Text field of tEXt chunk. Can be at most 2GB.

**Methods:**

- `fn new<impl Into<String>, impl Into<String>>(keyword: impl Trait, text: impl Trait) -> Self` - Constructs a new TEXtChunk.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **EncodableTextChunk**
  - `fn encode<W>(self: &Self, w: & mut W) -> Result<(), EncodingError>` - Encodes TEXtChunk to a Writer. The keyword and text are separated by a byte of zeroes.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## png::text_metadata::ZTXtChunk

*Struct*

Struct representing a zTXt chunk

**Fields:**
- `keyword: String` - Keyword field of the tEXt chunk. Needs to be between 1-79 bytes when encoded as Latin-1.

**Methods:**

- `fn new<impl Into<String>, impl Into<String>>(keyword: impl Trait, text: impl Trait) -> Self` - Creates a new ZTXt chunk.
- `fn decompress_text(self: & mut Self) -> Result<(), DecodingError>` - Decompresses the inner text, mutating its own state. Can only handle decompressed text up to `DECOMPRESSION_LIMIT` bytes.
- `fn decompress_text_with_limit(self: & mut Self, limit: usize) -> Result<(), DecodingError>` - Decompresses the inner text, mutating its own state. Can only handle decompressed text up to `limit` bytes.
- `fn get_text(self: &Self) -> Result<String, DecodingError>` - Decompresses the inner text, and returns it as a `String`.
- `fn compress_text(self: & mut Self) -> Result<(), EncodingError>` - Compresses the inner text, mutating its own state.

**Traits:** Eq

**Trait Implementations:**

- **EncodableTextChunk**
  - `fn encode<W>(self: &Self, w: & mut W) -> Result<(), EncodingError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



