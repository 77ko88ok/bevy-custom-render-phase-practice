**futures_util > stream > stream > filter_map**

# Module: stream::stream::filter_map

## Contents

**Structs**

- [`FilterMap`](#filtermap) - Stream for the [`filter_map`](super::StreamExt::filter_map) method.

---

## futures_util::stream::stream::filter_map::FilterMap

*Struct*

Stream for the [`filter_map`](super::StreamExt::filter_map) method.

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

- **FusedStream**
  - `fn is_terminated(self: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<T>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



