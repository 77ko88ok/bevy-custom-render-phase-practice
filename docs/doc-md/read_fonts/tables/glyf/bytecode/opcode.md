**read_fonts > tables > glyf > bytecode > opcode**

# Module: tables::glyf::bytecode::opcode

## Contents

**Enums**

- [`Opcode`](#opcode) - Operation code for a TrueType instruction.

---

## read_fonts::tables::glyf::bytecode::opcode::Opcode

*Enum*

Operation code for a TrueType instruction.

See [the TrueType instruction set](https://learn.microsoft.com/en-us/typography/opentype/spec/tt_instructions)
from the OpenType specification for more detail.

**Variants:**
- `SVTCA0`
- `SVTCA1`
- `SPVTCA0`
- `SPVTCA1`
- `SFVTCA0`
- `SFVTCA1`
- `SPVTL0`
- `SPVTL1`
- `SFVTL0`
- `SFVTL1`
- `SPVFS`
- `SFVFS`
- `GPV`
- `GFV`
- `SFVTPV`
- `ISECT`
- `SRP0`
- `SRP1`
- `SRP2`
- `SZP0`
- `SZP1`
- `SZP2`
- `SZPS`
- `SLOOP`
- `RTG`
- `RTHG`
- `SMD`
- `ELSE`
- `JMPR`
- `SCVTCI`
- `SSWCI`
- `SSW`
- `DUP`
- `POP`
- `CLEAR`
- `SWAP`
- `DEPTH`
- `CINDEX`
- `MINDEX`
- `ALIGNPTS`
- `INS28`
- `UTP`
- `LOOPCALL`
- `CALL`
- `FDEF`
- `ENDF`
- `MDAP0`
- `MDAP1`
- `IUP0`
- `IUP1`
- `SHP0`
- `SHP1`
- `SHC0`
- `SHC1`
- `SHZ0`
- `SHZ1`
- `SHPIX`
- `IP`
- `MSIRP0`
- `MSIRP1`
- `ALIGNRP`
- `RTDG`
- `MIAP0`
- `MIAP1`
- `NPUSHB`
- `NPUSHW`
- `WS`
- `RS`
- `WCVTP`
- `RCVT`
- `GC0`
- `GC1`
- `SCFS`
- `MD0`
- `MD1`
- `MPPEM`
- `MPS`
- `FLIPON`
- `FLIPOFF`
- `DEBUG`
- `LT`
- `LTEQ`
- `GT`
- `GTEQ`
- `EQ`
- `NEQ`
- `ODD`
- `EVEN`
- `IF`
- `EIF`
- `AND`
- `OR`
- `NOT`
- `DELTAP1`
- `SDB`
- `SDS`
- `ADD`
- `SUB`
- `DIV`
- `MUL`
- `ABS`
- `NEG`
- `FLOOR`
- `CEILING`
- `ROUND00`
- `ROUND01`
- `ROUND10`
- `ROUND11`
- `NROUND00`
- `NROUND01`
- `NROUND10`
- `NROUND11`
- `WCVTF`
- `DELTAP2`
- `DELTAP3`
- `DELTAC1`
- `DELTAC2`
- `DELTAC3`
- `SROUND`
- `S45ROUND`
- `JROT`
- `JROF`
- `ROFF`
- `INS7B`
- `RUTG`
- `RDTG`
- `SANGW`
- `AA`
- `FLIPPT`
- `FLIPRGON`
- `FLIPRGOFF`
- `INS83`
- `INS84`
- `SCANCTRL`
- `SDPVTL0`
- `SDPVTL1`
- `GETINFO`
- `IDEF`
- `ROLL`
- `MAX`
- `MIN`
- `SCANTYPE`
- `INSTCTRL`
- `INS8F`
- `INS90`
- `GETVARIATION`
- `GETDATA`
- `INS93`
- `INS94`
- `INS95`
- `INS96`
- `INS97`
- `INS98`
- `INS99`
- `INS9A`
- `INS9B`
- `INS9C`
- `INS9D`
- `INS9E`
- `INS9F`
- `INSA0`
- `INSA1`
- `INSA2`
- `INSA3`
- `INSA4`
- `INSA5`
- `INSA6`
- `INSA7`
- `INSA8`
- `INSA9`
- `INSAA`
- `INSAB`
- `INSAC`
- `INSAD`
- `INSAE`
- `INSAF`
- `PUSHB000`
- `PUSHB001`
- `PUSHB010`
- `PUSHB011`
- `PUSHB100`
- `PUSHB101`
- `PUSHB110`
- `PUSHB111`
- `PUSHW000`
- `PUSHW001`
- `PUSHW010`
- `PUSHW011`
- `PUSHW100`
- `PUSHW101`
- `PUSHW110`
- `PUSHW111`
- `MDRP00000`
- `MDRP00001`
- `MDRP00010`
- `MDRP00011`
- `MDRP00100`
- `MDRP00101`
- `MDRP00110`
- `MDRP00111`
- `MDRP01000`
- `MDRP01001`
- `MDRP01010`
- `MDRP01011`
- `MDRP01100`
- `MDRP01101`
- `MDRP01110`
- `MDRP01111`
- `MDRP10000`
- `MDRP10001`
- `MDRP10010`
- `MDRP10011`
- `MDRP10100`
- `MDRP10101`
- `MDRP10110`
- `MDRP10111`
- `MDRP11000`
- `MDRP11001`
- `MDRP11010`
- `MDRP11011`
- `MDRP11100`
- `MDRP11101`
- `MDRP11110`
- `MDRP11111`
- `MIRP00000`
- `MIRP00001`
- `MIRP00010`
- `MIRP00011`
- `MIRP00100`
- `MIRP00101`
- `MIRP00110`
- `MIRP00111`
- `MIRP01000`
- `MIRP01001`
- `MIRP01010`
- `MIRP01011`
- `MIRP01100`
- `MIRP01101`
- `MIRP01110`
- `MIRP01111`
- `MIRP10000`
- `MIRP10001`
- `MIRP10010`
- `MIRP10011`
- `MIRP10100`
- `MIRP10101`
- `MIRP10110`
- `MIRP10111`
- `MIRP11000`
- `MIRP11001`
- `MIRP11010`
- `MIRP11011`
- `MIRP11100`
- `MIRP11101`
- `MIRP11110`
- `MIRP11111`

**Methods:**

- `fn from_byte(byte: u8) -> Self` - Creates an opcode from the given byte.
- `fn name(self: Self) -> &'static str` - Returns a more descriptive name for the opcode.
- `fn is_push(self: Self) -> bool` - Returns true if this is an instruction that pushes values onto the

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



