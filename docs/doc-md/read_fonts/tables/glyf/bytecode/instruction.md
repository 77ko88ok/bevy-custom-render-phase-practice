**read_fonts > tables > glyf > bytecode > instruction**

# Module: tables::glyf::bytecode::instruction

## Contents

**Structs**

- [`InlineOperands`](#inlineoperands) - Sequence of instruction operands that are encoded directly in the bytecode.
- [`Instruction`](#instruction) - Decoded TrueType instruction.

---

## read_fonts::tables::glyf::bytecode::instruction::InlineOperands

*Struct*

Sequence of instruction operands that are encoded directly in the bytecode.

This is only used for push instructions.

**Generic Parameters:**
- 'a

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of operands.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no operands.
- `fn values(self: &Self) -> impl Trait` - Returns an iterator over the operand values.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::glyf::bytecode::instruction::Instruction

*Struct*

Decoded TrueType instruction.

**Generic Parameters:**
- 'a

**Fields:**
- `opcode: super::Opcode` - Operation code.
- `inline_operands: InlineOperands<'a>` - Instruction operands that were decoded from the bytecode.
- `pc: usize` - Program counter -- offset into the bytecode where this

**Traits:** Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



