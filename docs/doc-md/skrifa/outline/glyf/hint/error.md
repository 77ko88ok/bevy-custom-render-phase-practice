**skrifa > outline > glyf > hint > error**

# Module: outline::glyf::hint::error

## Contents

**Structs**

- [`HintError`](#hinterror) - Hinting error with additional context.

**Enums**

- [`HintErrorKind`](#hinterrorkind) - Errors that may occur when interpreting TrueType bytecode.

---

## skrifa::outline::glyf::hint::error::HintError

*Struct*

Hinting error with additional context.

**Fields:**
- `program: super::program::Program`
- `glyph_id: Option<crate::GlyphId>`
- `pc: usize`
- `opcode: Option<read_fonts::tables::glyf::bytecode::Opcode>`
- `kind: HintErrorKind`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## skrifa::outline::glyf::hint::error::HintErrorKind

*Enum*

Errors that may occur when interpreting TrueType bytecode.

**Variants:**
- `UnexpectedEndOfBytecode`
- `UnhandledOpcode(read_fonts::tables::glyf::bytecode::Opcode)`
- `DefinitionInGlyphProgram`
- `NestedDefinition`
- `DefinitionTooLarge`
- `TooManyDefinitions`
- `InvalidDefinition(usize)`
- `ValueStackOverflow`
- `ValueStackUnderflow`
- `CallStackOverflow`
- `CallStackUnderflow`
- `InvalidStackValue(i32)`
- `InvalidPointIndex(usize)`
- `InvalidPointRange(usize, usize)`
- `InvalidContourIndex(usize)`
- `InvalidCvtIndex(usize)`
- `InvalidStorageIndex(usize)`
- `DivideByZero`
- `InvalidZoneIndex(i32)`
- `NegativeLoopCounter`
- `InvalidJump`
- `ExceededExecutionBudget`



