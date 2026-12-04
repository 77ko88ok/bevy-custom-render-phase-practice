**toml_parser > decoder**

# Module: decoder

## Contents

**Enums**

- [`Encoding`](#encoding)

**Traits**

- [`StringBuilder`](#stringbuilder)

---

## toml_parser::decoder::Encoding

*Enum*

**Variants:**
- `LiteralString`
- `BasicString`
- `MlLiteralString`
- `MlBasicString`

**Methods:**

- `fn description(self: &Self) -> &'static str`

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
- **Clone**
  - `fn clone(self: &Self) -> Self`



## toml_parser::decoder::StringBuilder

*Trait*

**Methods:**

- `clear`
- `push_str`
- `push_char`



