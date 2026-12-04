**anstyle_parse > state > definitions**

# Module: state::definitions

## Contents

**Enums**

- [`Action`](#action)
- [`State`](#state)

---

## anstyle_parse::state::definitions::Action

*Enum*

**Variants:**
- `Nop`
- `Clear`
- `Collect`
- `CsiDispatch`
- `EscDispatch`
- `Execute`
- `Hook`
- `Ignore`
- `OscEnd`
- `OscPut`
- `OscStart`
- `Param`
- `Print`
- `Put`
- `Unhook`
- `BeginUtf8`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **TryFrom**
  - `fn try_from(raw: u8) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## anstyle_parse::state::definitions::State

*Enum*

**Variants:**
- `Anywhere`
- `CsiEntry`
- `CsiIgnore`
- `CsiIntermediate`
- `CsiParam`
- `DcsEntry`
- `DcsIgnore`
- `DcsIntermediate`
- `DcsParam`
- `DcsPassthrough`
- `Escape`
- `EscapeIntermediate`
- `Ground`
- `OscString`
- `SosPmApcString`
- `Utf8`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **TryFrom**
  - `fn try_from(raw: u8) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



