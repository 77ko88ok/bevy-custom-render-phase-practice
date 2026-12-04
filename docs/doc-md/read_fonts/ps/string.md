**read_fonts > ps > string**

# Module: ps::string

## Contents

**Structs**

- [`Sid`](#sid) - PostScript string identifier (SID).

**Constants**

- [`STANDARD_STRINGS`](#standard_strings) - The PostScript standard string set.

---

## read_fonts::ps::string::STANDARD_STRINGS

*Constant*: `&[&str]`

The PostScript standard string set.

See "Appendix A - Standard Strings" in <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf>



## read_fonts::ps::string::Sid

*Struct*

PostScript string identifier (SID).

**Tuple Struct**: `()`

**Methods:**

- `fn new(raw: u16) -> Self` - Creates an identifier from a 16-bit unsigned integer.
- `fn to_u16(self: Self) -> u16` - Returns the underlying identifier as a 16-bit unsigned integer.
- `fn resolve_standard(self: Self) -> Result<&'static [u8], usize>` - Resolves the identifier as a standard string.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: i32) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



