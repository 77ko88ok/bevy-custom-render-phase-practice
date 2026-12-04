**windows_core > guid**

# Module: guid

## Contents

**Structs**

- [`GUID`](#guid) - A globally unique identifier ([GUID](https://docs.microsoft.com/en-us/windows/win32/api/guiddef/ns-guiddef-guid))

---

## windows_core::guid::GUID

*Struct*

A globally unique identifier ([GUID](https://docs.microsoft.com/en-us/windows/win32/api/guiddef/ns-guiddef-guid))
used to identify COM and WinRT interfaces.

**Fields:**
- `data1: u32` - Specifies the first 8 hexadecimal digits.
- `data2: u16` - Specifies the first group of 4 hexadecimal digits.
- `data3: u16` - Specifies the second group of 4 hexadecimal digits.
- `data4: [u8; 8]` - The first 2 bytes contain the third group of 4 hexadecimal digits. The remaining 6 bytes contain the final 12 hexadecimal digits.

**Methods:**

- `fn new() -> Result<Self>` - Creates a unique `GUID` value.
- `fn zeroed() -> Self` - Creates a `GUID` represented by the all-zero byte-pattern.
- `fn from_values(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Self` - Creates a `GUID` with the given constant values.
- `fn from_u128(uuid: u128) -> Self` - Creates a `GUID` from a `u128` value.
- `fn to_u128(self: &Self) -> u128` - Converts a `GUID` to a `u128` value.
- `fn from_signature(signature: imp::ConstBuffer) -> Self` - Creates a `GUID` for a "generic" WinRT type.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: u128) -> Self`
- **TryFrom**
  - `fn try_from(from: &str) -> Result<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



