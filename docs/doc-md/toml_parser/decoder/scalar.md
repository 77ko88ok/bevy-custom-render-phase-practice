**toml_parser > decoder > scalar**

# Module: decoder::scalar

## Contents

**Enums**

- [`IntegerRadix`](#integerradix)
- [`ScalarKind`](#scalarkind)

---

## toml_parser::decoder::scalar::IntegerRadix

*Enum*

**Variants:**
- `Dec`
- `Hex`
- `Oct`
- `Bin`

**Methods:**

- `fn description(self: &Self) -> &'static str`
- `fn value(self: &Self) -> u32`
- `fn invalid_description(self: &Self) -> &'static str`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## toml_parser::decoder::scalar::ScalarKind

*Enum*

**Variants:**
- `String`
- `Boolean(bool)`
- `DateTime`
- `Float`
- `Integer(IntegerRadix)`

**Methods:**

- `fn description(self: &Self) -> &'static str`
- `fn invalid_description(self: &Self) -> &'static str`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



