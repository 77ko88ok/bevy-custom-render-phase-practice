**ktx2 > Reader**

# Module: Reader

## Contents

**Functions**

- [`dfd_blocks`](#dfd_blocks) - The Data Format Descriptor blocks. Most KTX2 files contain exactly
- [`key_value_data`](#key_value_data) - Iterator over key/value metadata pairs. Keys are UTF-8 strings;
- [`levels`](#levels) - Iterator over the texture's mip levels, ordered largest to smallest
- [`new`](#new) - Parse and validate a KTX2 buffer.
- [`supercompression_global_data`](#supercompression_global_data) - Supercompression Global Data (SGD) section. Currently only used by

---

## ktx2::Reader::dfd_blocks

*Function*

The Data Format Descriptor blocks. Most KTX2 files contain exactly
one [`dfd::Block::Basic`] block. Use this to inspect color model,
transfer function, primaries, and per-sample layout.

```rust
fn dfd_blocks(self: &Self) -> &[dfd::Block]
```



## ktx2::Reader::key_value_data

*Function*

Iterator over key/value metadata pairs. Keys are UTF-8 strings;
values are raw bytes (often NUL-terminated UTF-8, but not always).

# Standard Keys

The KTX specification defines a number of standard keys. Most commonly,
the `KTXwriter` key is used to indicate the tool that wrote the file.

For a full list of standard keys, see the [KTX specification](https://github.khronos.org/KTX-Specification/ktxspec.v2.html#_keyvalue_data).

```rust
fn key_value_data(self: &Self) -> KeyValueDataIterator
```



## ktx2::Reader::levels

*Function*

Iterator over the texture's mip levels, ordered largest to smallest
(level 0 first, level *N-1* last). Each [`Level`] contains the raw
(possibly supercompressed) bytes for that level.

```rust
fn levels(self: &Self) -> impl Trait
```



## ktx2::Reader::new

*Function*

Parse and validate a KTX2 buffer.

Validates the header magic, all section bounds, the DFD, and the level
index. Returns [`ParseError`] on any structural problem.

```rust
fn new(input: Data) -> Result<Self, ParseError>
```



## ktx2::Reader::supercompression_global_data

*Function*

Supercompression Global Data (SGD) section. Currently only used by
BasisLZ (scheme 1) for codebooks and image descriptors. Empty for
other schemes.

```rust
fn supercompression_global_data(self: &Self) -> &[u8]
```



