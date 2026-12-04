**read_fonts > tables > glyf > bytecode > decode > Decoder**

# Module: tables::glyf::bytecode::decode::Decoder

## Contents

**Functions**

- [`decode`](#decode) - Decodes the next instruction.

---

## read_fonts::tables::glyf::bytecode::decode::Decoder::decode

*Function*

Decodes the next instruction.

Returns `None` at the end of the bytecode stream.

```rust
fn decode(self: & mut Self) -> Option<Result<Instruction<'a>, DecodeError>>
```



