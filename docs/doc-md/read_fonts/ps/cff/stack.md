**read_fonts > ps > cff > stack**

# Module: ps::cff::stack

## Contents

**Structs**

- [`Stack`](#stack) - Operand stack for DICTs and charstrings.

**Enums**

- [`Number`](#number) - Either a signed 32-bit integer or a 16.16 fixed point number.

---

## read_fonts::ps::cff::stack::Number

*Enum*

Either a signed 32-bit integer or a 16.16 fixed point number.

This represents the CFF "number" operand type.
See "Table 6 Operand Types" at <https://adobe-type-tools.github.io/font-tech-notes/pdfs/5176.CFF.pdf>

**Variants:**
- `I32(i32)`
- `Fixed(types::Fixed)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(value: i32) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: Fixed) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## read_fonts::ps::cff::stack::Stack

*Struct*

Operand stack for DICTs and charstrings.

The operand stack can contain either 32-bit integers or 16.16 fixed point
values. The type is known when pushing to the stack and the expected type
is also known (based on the operator) when reading from the stack, so the
conversion is performed on demand at read time.

Storing the entries as an enum would require 8 bytes each and since these
objects are created on the _stack_, we reduce the required size by storing
the entries in parallel arrays holding the raw 32-bit value and a flag that
tracks which values are fixed point.

**Methods:**

- `fn new() -> Self`
- `fn is_empty(self: &Self) -> bool`
- `fn len(self: &Self) -> usize`
- `fn verify_exact_len(self: &Self, len: usize) -> Result<(), Error>`
- `fn verify_at_least_len(self: &Self, len: usize) -> Result<(), Error>`
- `fn len_is_odd(self: &Self) -> bool` - Returns true if the number of elements on the stack is odd.
- `fn clear(self: & mut Self)`
- `fn reverse(self: & mut Self)` - Reverse the order of all elements on the stack.
- `fn push<impl Into<Number>>(self: & mut Self, number: impl Trait) -> Result<(), Error>`
- `fn set<impl Into<Number>>(self: & mut Self, index: usize, number: impl Trait) -> Result<(), Error>` - Sets the element at `index` to the given `number`.
- `fn drop(self: & mut Self, n: usize)` - Drops `n` elements from the top of the stack.
- `fn get_i32(self: &Self, index: usize) -> Result<i32, Error>` - Returns the 32-bit integer at the given index on the stack.
- `fn get_fixed(self: &Self, index: usize) -> Result<Fixed, Error>` - Returns the 16.16 fixed point value at the given index on the stack.
- `fn pop_i32(self: & mut Self) -> Result<i32, Error>` - Pops a 32-bit integer from the top of stack.
- `fn pop_fixed(self: & mut Self) -> Result<Fixed, Error>` - Pops a 16.16 fixed point value from the top of the stack.
- `fn fixed_values(self: &Self) -> impl Trait` - Returns an iterator yielding all elements on the stack
- `fn fixed_array<const N>(self: &Self, first_index: usize) -> Result<[Fixed; N], Error>` - Returns an array of `N` 16.16 fixed point values starting at
- `fn number_values(self: &Self) -> impl Trait` - Returns an iterator yielding all elements on the stack as number
- `fn apply_delta_prefix_sum(self: & mut Self)` - Apply a prefix sum to decode delta-encoded numbers.
- `fn apply_blend(self: & mut Self, blend_state: &BlendState) -> Result<(), Error>` - Apply the `blend` operator.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



