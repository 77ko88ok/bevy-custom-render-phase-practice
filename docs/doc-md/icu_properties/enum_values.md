**icu_properties > enum_values**

# Module: enum_values

## Contents

**Structs**

- [`GeneralCategoryULE`](#generalcategoryule) - [`ULE`](zerovec::ule::ULE) type for GeneralCategory

**Enums**

- [`GeneralCategory`](#generalcategory)

---

## icu_properties::enum_values::GeneralCategory

*Enum*

**Variants:**
- `Unassigned`
- `UppercaseLetter`
- `LowercaseLetter`
- `TitlecaseLetter`
- `ModifierLetter`
- `OtherLetter`
- `NonspacingMark`
- `EnclosingMark`
- `SpacingMark`
- `DecimalNumber`
- `LetterNumber`
- `OtherNumber`
- `SpaceSeparator`
- `LineSeparator`
- `ParagraphSeparator`
- `Control`
- `Format`
- `PrivateUse`
- `Surrogate`
- `DashPunctuation`
- `OpenPunctuation`
- `ClosePunctuation`
- `ConnectorPunctuation`
- `OtherPunctuation`
- `MathSymbol`
- `CurrencySymbol`
- `ModifierSymbol`
- `OtherSymbol`
- `InitialPunctuation`
- `FinalPunctuation`

**Methods:**


**Traits:** Copy, NamedEnumeratedProperty, ParseableEnumeratedProperty, EnumeratedProperty, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(val: u8) -> Result<Self, GeneralCategoryOutOfBoundsError>` - Construct this [`GeneralCategory`] from an integer, returning
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(other: <Self as >::ULE) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`



## icu_properties::enum_values::GeneralCategoryULE

*Struct*

[`ULE`](zerovec::ule::ULE) type for GeneralCategory

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), zerovec::ule::UleError>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



