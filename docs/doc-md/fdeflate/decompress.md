**fdeflate > decompress**

# Module: decompress

## Contents

**Structs**

- [`Decompressor`](#decompressor) - Decompressor for arbitrary zlib streams.

**Enums**

- [`BoundedDecompressionError`](#boundeddecompressionerror) - An error encountered while decompressing a deflate stream given a bounded maximum output.
- [`DecompressionError`](#decompressionerror) - An error encountered while decompressing a deflate stream.

**Functions**

- [`decompress_to_vec`](#decompress_to_vec) - Decompress the given data.
- [`decompress_to_vec_bounded`](#decompress_to_vec_bounded) - Decompress the given data, returning an error if the output is larger than

---

## fdeflate::decompress::BoundedDecompressionError

*Enum*

An error encountered while decompressing a deflate stream given a bounded maximum output.

**Variants:**
- `DecompressionError{ inner: DecompressionError }` - The input is not a valid deflate stream.
- `OutputTooLarge{ partial_output: Vec<u8> }` - The output is too large.

**Trait Implementations:**

- **From**
  - `fn from(inner: DecompressionError) -> Self`



## fdeflate::decompress::DecompressionError

*Enum*

An error encountered while decompressing a deflate stream.

**Variants:**
- `BadZlibHeader` - The zlib header is corrupt.
- `InsufficientInput` - All input was consumed, but the end of the stream hasn't been reached.
- `InvalidBlockType` - A block header specifies an invalid block type.
- `InvalidUncompressedBlockLength` - An uncompressed block's NLEN value is invalid.
- `InvalidHlit` - Too many literals were specified.
- `InvalidHdist` - Too many distance codes were specified.
- `InvalidCodeLengthRepeat` - Attempted to repeat a previous code before reading any codes, or past the end of the code
- `BadCodeLengthHuffmanTree` - The stream doesn't specify a valid huffman tree.
- `BadLiteralLengthHuffmanTree` - The stream doesn't specify a valid huffman tree.
- `BadDistanceHuffmanTree` - The stream doesn't specify a valid huffman tree.
- `InvalidLiteralLengthCode` - The stream contains a literal/length code that was not allowed by the header.
- `InvalidDistanceCode` - The stream contains a distance code that was not allowed by the header.
- `InputStartsWithRun` - The stream contains contains back-reference as the first symbol.
- `DistanceTooFarBack` - The stream contains a back-reference that is too far back.
- `WrongChecksum` - The deflate stream checksum is incorrect.
- `ExtraInput` - Extra input data.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fdeflate::decompress::Decompressor

*Struct*

Decompressor for arbitrary zlib streams.

**Methods:**

- `fn new() -> Self` - Create a new decompressor.
- `fn ignore_adler32(self: & mut Self)` - Ignore the checksum at the end of the stream.
- `fn read(self: & mut Self, input: &[u8], output: & mut [u8], output_position: usize, end_of_input: bool) -> Result<(usize, usize), DecompressionError>` - Decompresses a chunk of data.
- `fn is_done(self: &Self) -> bool` - Returns true if the decompressor has finished decompressing the input.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## fdeflate::decompress::decompress_to_vec

*Function*

Decompress the given data.

```rust
fn decompress_to_vec(input: &[u8]) -> Result<Vec<u8>, DecompressionError>
```



## fdeflate::decompress::decompress_to_vec_bounded

*Function*

Decompress the given data, returning an error if the output is larger than
`maxlen` bytes.

```rust
fn decompress_to_vec_bounded(input: &[u8], maxlen: usize) -> Result<Vec<u8>, BoundedDecompressionError>
```



