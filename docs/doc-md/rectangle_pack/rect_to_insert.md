**rectangle_pack > rect_to_insert**

# Module: rect_to_insert

## Contents

**Structs**

- [`RectToInsert`](#recttoinsert) - A rectangle that we want to insert into a target bin

---

## rectangle_pack::rect_to_insert::RectToInsert

*Struct*

A rectangle that we want to insert into a target bin

**Methods:**

- `fn width(self: &Self) -> u32`
- `fn height(self: &Self) -> u32`
- `fn depth(self: &Self) -> u32`
- `fn new(width: u32, height: u32, depth: u32) -> Self`

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



