**winnow > stream > range**

# Module: stream::range

## Contents

**Structs**

- [`Range`](#range) - A range bounded inclusively for counting parses performed

---

## winnow::stream::range::Range

*Struct*

A range bounded inclusively for counting parses performed

This is flexible in what can be converted to a [Range]:
```rust
# #[cfg(all(feature = "std", feature = "parser"))] {
# use winnow::prelude::*;
# use winnow::token::any;
# use winnow::combinator::repeat;
# fn inner(input: &mut &str) -> ModalResult<char> {
#     any.parse_next(input)
# }
# let mut input = "0123456789012345678901234567890123456789";
# let input = &mut input;
let parser: Vec<_> = repeat(5, inner).parse_next(input).unwrap();
# let mut input = "0123456789012345678901234567890123456789";
# let input = &mut input;
let parser: Vec<_> = repeat(.., inner).parse_next(input).unwrap();
# let mut input = "0123456789012345678901234567890123456789";
# let input = &mut input;
let parser: Vec<_> = repeat(1.., inner).parse_next(input).unwrap();
# let mut input = "0123456789012345678901234567890123456789";
# let input = &mut input;
let parser: Vec<_> = repeat(5..8, inner).parse_next(input).unwrap();
# let mut input = "0123456789012345678901234567890123456789";
# let input = &mut input;
let parser: Vec<_> = repeat(5..=8, inner).parse_next(input).unwrap();
# }
```

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(_: core::ops::RangeFull) -> Self`
- **From**
  - `fn from(fixed: usize) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(range: core::ops::RangeInclusive<usize>) -> Self`
- **From**
  - `fn from(range: core::ops::RangeFrom<usize>) -> Self`
- **From**
  - `fn from(range: core::ops::Range<usize>) -> Self`
- **RangeBounds**
  - `fn start_bound(self: &Self) -> core::ops::Bound<&usize>`
  - `fn end_bound(self: &Self) -> core::ops::Bound<&usize>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(range: core::ops::RangeToInclusive<usize>) -> Self`
- **From**
  - `fn from(range: core::ops::RangeTo<usize>) -> Self`



