**ktx2 > error**

# Module: error

## Contents

**Enums**

- [`ParseError`](#parseerror) - Error, that happened when data doesn't satisfy expected parameters.

---

## ktx2::error::ParseError

*Enum*

Error, that happened when data doesn't satisfy expected parameters.

**Variants:**
- `BadMagic` - Unexpected magic numbers
- `ZeroWidth` - Zero pixel width
- `ZeroFaceCount` - Zero face count
- `InvalidSampleBitLength` - Data Format Descriptor had an invalid sample bit length.
- `UnexpectedEnd` - Unexpected end of buffer

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



