**skrifa > outline > glyf > hint > program**

# Module: outline::glyf::hint::program

## Contents

**Enums**

- [`Program`](#program) - Describes the source for a piece of bytecode.

---

## skrifa::outline::glyf::hint::program::Program

*Enum*

Describes the source for a piece of bytecode.

**Variants:**
- `Font` - Program that initializes the function and instruction tables. Stored
- `ControlValue` - Program that initializes CVT and storage based on font size and other
- `Glyph` - Glyph specified program. Stored per-glyph in the `glyf` table.



