**futures_util > stream > try_stream > try_ready_chunks**

# Module: stream::try_stream::try_ready_chunks

## Contents

**Structs**

- [`TryReadyChunks`](#tryreadychunks) - Stream for the [`try_ready_chunks`](super::TryStreamExt::try_ready_chunks) method.
- [`TryReadyChunksError`](#tryreadychunkserror) - Error indicating, that while chunk was collected inner stream produced an error.

---

## futures_util::stream::try_stream::try_ready_chunks::TryReadyChunks

*Struct*

Stream for the [`try_ready_chunks`](super::TryStreamExt::try_ready_chunks) method.

**Generic Parameters:**
- St

**Methods:**

- `fn get_ref(self: &Self) -> &St` - Acquires a reference to the underlying sink or stream that this combinator is
- `fn get_mut(self: & mut Self) -> & mut St` - Acquires a mutable reference to the underlying sink or stream that this
- `fn get_pin_mut(self: core::pin::Pin<& mut Self>) -> core::pin::Pin<& mut St>` - Acquires a pinned mutable reference to the underlying sink or stream that this
- `fn into_inner(self: Self) -> St` - Consumes this combinator, returning the underlying sink or stream.

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FusedStream**
  - `fn is_terminated(self: &Self) -> bool`



## futures_util::stream::try_stream::try_ready_chunks::TryReadyChunksError

*Struct*

Error indicating, that while chunk was collected inner stream produced an error.

Contains all items that were collected before an error occurred, and the stream error itself.

**Generic Parameters:**
- T
- E

**Tuple Struct**: `(alloc::vec::Vec<T>, E)`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



