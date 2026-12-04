**fontique > family**

# Module: family

## Contents

**Structs**

- [`FamilyId`](#familyid) - Unique identifier for a font family.
- [`FamilyInfo`](#familyinfo) - Named set of fonts that are instances of a core design.

---

## fontique::family::FamilyId

*Struct*

Unique identifier for a font family.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new unique identifier.
- `fn to_u64(self: Self) -> u64` - Returns the underlying integer value.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## fontique::family::FamilyInfo

*Struct*

Named set of fonts that are instances of a core design.

**Tuple Struct**: `()`

**Methods:**

- `fn new<impl IntoIterator<Item = FontInfo>>(name: FamilyName, fonts: impl Trait) -> Self` - Creates a new font family object with the given name and collection of
- `fn id(self: &Self) -> FamilyId` - Returns the unique identifier for the family.
- `fn name(self: &Self) -> &str` - Returns the name of the family.
- `fn fonts(self: &Self) -> &[FontInfo]` - Returns the collection of fonts that are members of the family.
- `fn default_font_index(self: &Self) -> usize` - Returns index of the default font of the family.
- `fn default_font(self: &Self) -> Option<&FontInfo>` - Returns the default font of the family.
- `fn match_index(self: &Self, width: FontWidth, style: FontStyle, weight: FontWeight, synthesize_style: bool) -> Option<usize>` - Returns the index of the best font from the family for the given attributes.
- `fn match_font(self: &Self, width: FontWidth, style: FontStyle, weight: FontWeight, synthesize_style: bool) -> Option<&FontInfo>` - Selects the best font from the family for the given attributes.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



