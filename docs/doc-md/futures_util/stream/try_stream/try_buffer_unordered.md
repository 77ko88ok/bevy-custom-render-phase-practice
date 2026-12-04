**futures_util > stream > try_stream > try_buffer_unordered**

# Module: stream::try_stream::try_buffer_unordered

## Contents

**Structs**

- [`TryBufferUnordered`](#trybufferunordered) - Stream for the

---

## futures_util::stream::try_stream::try_buffer_unordered::TryBufferUnordered

*Struct*

Stream for the
[`try_buffer_unordered`](super::TryStreamExt::try_buffer_unordered) method.

**Generic Parameters:**
- St

**Methods:**

- `fn get_ref(self: &Self) -> &St` - Acquires a reference to the underlying sink or stream that this combinator is
- `fn get_mut(self: & mut Self) -> & mut St` - Acquires a mutable reference to the underlying sink or stream that this
- `fn get_pin_mut(self: core::pin::Pin<& mut Self>) -> core::pin::Pin<& mut St>` - Acquires a pinned mutable reference to the underlying sink or stream that this
- `fn into_inner(self: Self) -> St` - Consumes this combinator, returning the underlying sink or stream.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`



