**ntapi > ntnls**

# Module: ntnls

## Contents

**Structs**

- [`CPTABLEINFO`](#cptableinfo)
- [`NLSTABLEINFO`](#nlstableinfo)

**Statics**

- [`NlsAnsiCodePage`](#nlsansicodepage)
- [`NlsMbCodePageTag`](#nlsmbcodepagetag)
- [`NlsMbOemCodePageTag`](#nlsmboemcodepagetag)

**Constants**

- [`MAXIMUM_LEADBYTES`](#maximum_leadbytes)

**Type Aliases**

- [`PCPTABLEINFO`](#pcptableinfo)
- [`PNLSTABLEINFO`](#pnlstableinfo)

---

## ntapi::ntnls::CPTABLEINFO

*Struct*

**Fields:**
- `CodePage: winapi::shared::ntdef::USHORT`
- `MaximumCharacterSize: winapi::shared::ntdef::USHORT`
- `DefaultChar: winapi::shared::ntdef::USHORT`
- `UniDefaultChar: winapi::shared::ntdef::USHORT`
- `TransDefaultChar: winapi::shared::ntdef::USHORT`
- `TransUniDefaultChar: winapi::shared::ntdef::USHORT`
- `DBCSCodePage: winapi::shared::ntdef::USHORT`
- `LeadByte: [winapi::shared::ntdef::UCHAR; 12]`
- `MultiByteTable: winapi::shared::ntdef::PUSHORT`
- `WideCharTable: winapi::shared::ntdef::PVOID`
- `DBCSRanges: winapi::shared::ntdef::PUSHORT`
- `DBCSOffsets: winapi::shared::ntdef::PUSHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CPTABLEINFO`



## ntapi::ntnls::MAXIMUM_LEADBYTES

*Constant*: `usize`



## ntapi::ntnls::NLSTABLEINFO

*Struct*

**Fields:**
- `OemTableInfo: CPTABLEINFO`
- `AnsiTableInfo: CPTABLEINFO`
- `UpperCaseTable: winapi::shared::ntdef::PUSHORT`
- `LowerCaseTable: winapi::shared::ntdef::PUSHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> NLSTABLEINFO`



## ntapi::ntnls::NlsAnsiCodePage

*Static*

```rust
unsafe static mut NlsAnsiCodePage: USHORT
```



## ntapi::ntnls::NlsMbCodePageTag

*Static*

```rust
unsafe static mut NlsMbCodePageTag: BOOLEAN
```



## ntapi::ntnls::NlsMbOemCodePageTag

*Static*

```rust
unsafe static mut NlsMbOemCodePageTag: BOOLEAN
```



## ntapi::ntnls::PCPTABLEINFO

*Type Alias*: `*mut CPTABLEINFO`



## ntapi::ntnls::PNLSTABLEINFO

*Type Alias*: `*mut NLSTABLEINFO`



