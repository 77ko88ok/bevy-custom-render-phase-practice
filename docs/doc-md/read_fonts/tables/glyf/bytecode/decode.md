**read_fonts > tables > glyf > bytecode > decode**

# Module: tables::glyf::bytecode::decode

## Contents

**Structs**

- [`DecodeError`](#decodeerror) - An error returned by [`Decoder::decode`] if the end of the bytecode
- [`Decoder`](#decoder) - Decodes instructions from TrueType bytecode.

**Functions**

- [`decode_all`](#decode_all) - Returns an iterator that yields all instructions in the given bytecode

---

## read_fonts::tables::glyf::bytecode::decode::DecodeError

*Struct*

An error returned by [`Decoder::decode`] if the end of the bytecode
stream is reached unexpectedly.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## read_fonts::tables::glyf::bytecode::decode::Decoder

*Struct*

Decodes instructions from TrueType bytecode.

**Generic Parameters:**
- 'a

**Fields:**
- `bytecode: &'a [u8]` - The bytecode for the program.
- `pc: usize` - The "program counter" or current offset into the bytecode.

**Methods:**

- `fn new(bytecode: &'a [u8], pc: usize) -> Self` - Creates a new decoder for the given bytecode and program counter.
- `fn decode(self: & mut Self) -> Option<Result<Instruction<'a>, DecodeError>>` - Decodes the next instruction.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::glyf::bytecode::decode::decode_all

*Function*

Returns an iterator that yields all instructions in the given bytecode
starting at the specified program counter.

```rust
fn decode_all(bytecode: &[u8], pc: usize) -> impl Trait
```



