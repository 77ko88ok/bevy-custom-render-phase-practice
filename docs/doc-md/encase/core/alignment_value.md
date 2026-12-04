**encase > core > alignment_value**

# Module: core::alignment_value

## Contents

**Structs**

- [`AlignmentValue`](#alignmentvalue) - Helper type for alignment calculations

---

## encase::core::alignment_value::AlignmentValue

*Struct*

Helper type for alignment calculations

**Tuple Struct**: `()`

**Methods:**

- `fn new(val: u64) -> Self`
- `fn from_next_power_of_two_size(size: SizeValue) -> Self` - Returns an alignment that is the smallest power of two greater than the passed in `size`
- `fn get(self: &Self) -> u64`
- `fn max<const N>(input: [AlignmentValue; N]) -> AlignmentValue` - Returns the max alignment from an array of alignments
- `fn is_aligned(self: &Self, n: u64) -> bool` - Returns true if `n` is a multiple of this alignment
- `fn padding_needed_for(self: &Self, n: u64) -> u64` - Returns the amount of padding needed so that `n + padding` will be a multiple of this alignment
- `fn round_up(self: &Self, n: u64) -> u64` - Will round up the given `n` so that the returned value will be a multiple of this alignment
- `fn round_up_size(self: &Self, n: SizeValue) -> SizeValue` - Will round up the given `n` so that the returned value will be a multiple of this alignment

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



