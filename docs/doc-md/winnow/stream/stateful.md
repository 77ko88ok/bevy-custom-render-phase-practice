**winnow > stream > stateful**

# Module: stream::stateful

## Contents

**Structs**

- [`Stateful`](#stateful) - Thread global state through your parsers

---

## winnow::stream::stateful::Stateful

*Struct*

Thread global state through your parsers

Use cases
- Recursion checks
- Error recovery
- Debugging

# Example

```
# #[cfg(feature = "ascii")] {
# use std::cell::Cell;
# use winnow::prelude::*;
# use winnow::stream::Stateful;
# use winnow::ascii::alpha1;
# type Error = ();

#[derive(Debug)]
struct State<'s>(&'s mut u32);

impl<'s> State<'s> {
    fn count(&mut self) {
        *self.0 += 1;
    }
}

type Stream<'is> = Stateful<&'is str, State<'is>>;

fn word<'s>(i: &mut Stream<'s>) -> ModalResult<&'s str> {
  i.state.count();
  alpha1.parse_next(i)
}

let data = "Hello";
let mut state = 0;
let input = Stream { input: data, state: State(&mut state) };
let output = word.parse(input).unwrap();
assert_eq!(state, 1);
# }
```

**Generic Parameters:**
- I
- S

**Fields:**
- `input: I` - Inner input being wrapped in state
- `state: S` - User-provided state

**Traits:** Eq, Copy

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Stream**
  - `fn iter_offsets(self: &Self) -> <Self as >::IterOffsets`
  - `fn eof_offset(self: &Self) -> usize`
  - `fn next_token(self: & mut Self) -> Option<<Self as >::Token>`
  - `fn peek_token(self: &Self) -> Option<<Self as >::Token>`
  - `fn offset_for<P>(self: &Self, predicate: P) -> Option<usize>`
  - `fn offset_at(self: &Self, tokens: usize) -> Result<usize, Needed>`
  - `fn next_slice(self: & mut Self, offset: usize) -> <Self as >::Slice`
  - `fn next_slice_unchecked(self: & mut Self, offset: usize) -> <Self as >::Slice`
  - `fn peek_slice(self: &Self, offset: usize) -> <Self as >::Slice`
  - `fn peek_slice_unchecked(self: &Self, offset: usize) -> <Self as >::Slice`
  - `fn checkpoint(self: &Self) -> <Self as >::Checkpoint`
  - `fn reset(self: & mut Self, checkpoint: &<Self as >::Checkpoint)`
  - `fn trace(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **UpdateSlice**
  - `fn update_slice(self: Self, inner: <Self as >::Slice) -> Self`
- **Default**
  - `fn default() -> Self`
- **Compare**
  - `fn compare(self: &Self, other: U) -> CompareResult`
- **AsBytes**
  - `fn as_bytes(self: &Self) -> &[u8]`
- **Offset**
  - `fn offset_from(self: &Self, start: &Self) -> usize`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Location**
  - `fn previous_token_end(self: &Self) -> usize`
  - `fn current_token_start(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &I`
- **FindSlice**
  - `fn find_slice(self: &Self, substr: T) -> Option<core::ops::Range<usize>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsBStr**
  - `fn as_bstr(self: &Self) -> &[u8]`
- **Offset**
  - `fn offset_from(self: &Self, other: &<Self as Stream>::Checkpoint) -> usize`
- **StreamIsPartial**
  - `fn complete(self: & mut Self) -> <Self as >::PartialState`
  - `fn restore_partial(self: & mut Self, state: <Self as >::PartialState)`
  - `fn is_partial_supported() -> bool`
  - `fn is_partial(self: &Self) -> bool`
- **SliceLen**
  - `fn slice_len(self: &Self) -> usize`



