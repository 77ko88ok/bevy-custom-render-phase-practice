**yazi**

# Module: yazi

## Contents

**Structs**

- [`Adler32`](#adler32) - Rolling Adler-32 checksum.

**Enums**

- [`Error`](#error) - Errors that may occur during compression or decompression.
- [`Format`](#format) - Defines the format for a compressed bitstream.

---

## yazi::Adler32

*Struct*

Rolling Adler-32 checksum.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new checksum initialized to the default value.
- `fn from_buf(buf: &[u8]) -> Self` - Creates a checksum from a buffer.
- `fn update(self: & mut Self, buf: &[u8])` - Updates the checksum with bytes provided by the specified buffer.
- `fn finish(self: Self) -> u32` - Returns the checksum.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## yazi::Error

*Enum*

Errors that may occur during compression or decompression.

**Variants:**
- `Underflow` - Not enough input was provided.
- `InvalidBitstream` - The bitstream was corrupt.
- `Overflow` - Output buffer was too small.
- `Finished` - Attempt to write into a finished stream.
- `Io(io::Error)` - A system I/O error.

**Trait Implementations:**

- **From**
  - `fn from(error: io::Error) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## yazi::Format

*Enum*

Defines the format for a compressed bitstream.

**Variants:**
- `Raw` - Raw DEFLATE data.
- `Zlib` - Zlib header with an Adler-32 footer.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



