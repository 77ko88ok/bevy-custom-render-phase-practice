**winnow**

# Module: winnow

## Contents

**Modules**

- [`prelude`](#prelude) - Core concepts available for glob import
- [`stream`](#stream) - Stream capability for combinators to parse

---

## Module: prelude

Core concepts available for glob import

Including
- [`StreamIsPartial`][crate::stream::StreamIsPartial]
- [`Parser`]

## Example

```rust
# #[cfg(feature = "ascii")] {
use winnow::prelude::*;

fn parse_data(input: &mut &str) -> ModalResult<u64> {
    // ...
#   winnow::ascii::dec_uint(input)
}

fn main() {
  let result = parse_data.parse("100");
  assert_eq!(result, Ok(100));
}
# }
```



## Module: stream

Stream capability for combinators to parse

Stream types include:
- `&[u8]` and [`Bytes`] for binary data
- `&str` (aliased as [`Str`]) and [`BStr`] for UTF-8 data
- [`LocatingSlice`] can track the location within the original buffer to report
  [spans][crate::Parser::with_span]
- [`Stateful`] to thread global state through your parsers
- [`Partial`] can mark an input as partial buffer that is being streamed into
- [Custom stream types][crate::_topic::stream]



