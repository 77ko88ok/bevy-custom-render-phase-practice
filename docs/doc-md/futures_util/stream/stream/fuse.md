**futures_util > stream > stream > fuse**

# Module: stream::stream::fuse

## Contents

**Structs**

- [`Fuse`](#fuse) - Stream for the [`fuse`](super::StreamExt::fuse) method.

---

## futures_util::stream::stream::fuse::Fuse

*Struct*

Stream for the [`fuse`](super::StreamExt::fuse) method.

**Generic Parameters:**
- St

**Methods:**

- `fn is_done(self: &Self) -> bool` - Returns whether the underlying stream has finished or not.
- `fn get_ref(self: &Self) -> &St` - Acquires a reference to the underlying sink or stream that this combinator is
- `fn get_mut(self: & mut Self) -> & mut St` - Acquires a mutable reference to the underlying sink or stream that this
- `fn get_pin_mut(self: core::pin::Pin<& mut Self>) -> core::pin::Pin<& mut St>` - Acquires a pinned mutable reference to the underlying sink or stream that this
- `fn into_inner(self: Self) -> St` - Consumes this combinator, returning the underlying sink or stream.

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<S as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **FusedStream**
  - `fn is_terminated(self: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



