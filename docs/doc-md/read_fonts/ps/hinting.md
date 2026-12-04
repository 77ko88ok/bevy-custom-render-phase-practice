**read_fonts > ps > hinting**

# Module: ps::hinting

## Contents

**Structs**

- [`Blues`](#blues) - Operand for the `BlueValues`, `OtherBlues`, `FamilyBlues` and
- [`HintingParams`](#hintingparams) - Parameters used to generate the stem and counter zones for the hinting
- [`StemSnaps`](#stemsnaps) - Operand for the `StemSnapH` and `StemSnapV` operators.

**Constants**

- [`MAX_BLUE_VALUES`](#max_blue_values) - Maximum number of values in a set of blue alignment zones.
- [`MAX_STEM_SNAPS`](#max_stem_snaps) - Maximum number of stem snap parameters.

---

## read_fonts::ps::hinting::Blues

*Struct*

Operand for the `BlueValues`, `OtherBlues`, `FamilyBlues` and
`FamilyOtherBlues` operators.

These are used to generate zones when applying hints.

**Methods:**

- `fn new<impl Iterator<Item = Fixed>>(values: impl Trait) -> Self` - Creates a new set of blues from the given values.
- `fn values(self: &Self) -> &[(Fixed, Fixed)]` - Returns the blue value regions.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::hinting::HintingParams

*Struct*

Parameters used to generate the stem and counter zones for the hinting
algorithm.

**Fields:**
- `blues: Blues`
- `family_blues: Blues`
- `other_blues: Blues`
- `family_other_blues: Blues`
- `blue_scale: types::Fixed`
- `blue_shift: types::Fixed`
- `blue_fuzz: types::Fixed`
- `language_group: i32`

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## read_fonts::ps::hinting::MAX_BLUE_VALUES

*Constant*: `usize`

Maximum number of values in a set of blue alignment zones.



## read_fonts::ps::hinting::MAX_STEM_SNAPS

*Constant*: `usize`

Maximum number of stem snap parameters.



## read_fonts::ps::hinting::StemSnaps

*Struct*

Operand for the `StemSnapH` and `StemSnapV` operators.

These are used for stem darkening when applying hints.

**Methods:**

- `fn new<impl Iterator<Item = Fixed>>(values: impl Trait) -> Self` - Creates a new set of stem snaps for the given values.
- `fn values(self: &Self) -> &[Fixed]` - Returns the stem snap values.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



