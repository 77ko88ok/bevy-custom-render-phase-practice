**futures_util > stream > stream > take_while**

# Module: stream::stream::take_while

## Contents

**Structs**

- [`TakeWhile`](#takewhile) - Stream for the [`take_while`](super::StreamExt::take_while) method.

---

## futures_util::stream::stream::take_while::TakeWhile

*Struct*

Stream for the [`take_while`](super::StreamExt::take_while) method.

**Generic Parameters:**
- St
- Fut
- F

**Methods:**

- `fn get_ref(self: &Self) -> &St` - Acquires a reference to the underlying sink or stream that this combinator is
- `fn get_mut(self: & mut Self) -> & mut St` - Acquires a mutable reference to the underlying sink or stream that this
- `fn get_pin_mut(self: core::pin::Pin<& mut Self>) -> core::pin::Pin<& mut St>` - Acquires a pinned mutable reference to the underlying sink or stream that this
- `fn into_inner(self: Self) -> St` - Consumes this combinator, returning the underlying sink or stream.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FusedStream**
  - `fn is_terminated(self: &Self) -> bool`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<St as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



