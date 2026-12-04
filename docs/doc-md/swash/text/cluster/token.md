**swash > text > cluster > token**

# Module: text::cluster::token

## Contents

**Structs**

- [`Token`](#token) - Character input to the cluster parser.

---

## swash::text::cluster::token::Token

*Struct*

Character input to the cluster parser.

**Fields:**
- `ch: char` - The character.
- `offset: u32` - Offset of the character in code units.
- `len: u8` - Length of the character in code units.
- `info: super::CharInfo` - Character information.
- `data: super::UserData` - Arbitrary user data.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



