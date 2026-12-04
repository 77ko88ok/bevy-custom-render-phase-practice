**bevy_ecs > message > iterators**

# Module: message::iterators

## Contents

**Structs**

- [`MessageIterator`](#messageiterator) - An iterator that yields any unread messages from a [`MessageReader`](super::MessageReader) or [`MessageCursor`].
- [`MessageIteratorWithId`](#messageiteratorwithid) - An iterator that yields any unread messages (and their IDs) from a [`MessageReader`](super::MessageReader) or [`MessageCursor`].
- [`MessageParIter`](#messagepariter) - A parallel iterator over `Message`s.

---

## bevy_ecs::message::iterators::MessageIterator

*Struct*

An iterator that yields any unread messages from a [`MessageReader`](super::MessageReader) or [`MessageCursor`].

**Generic Parameters:**
- 'a
- M

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



## bevy_ecs::message::iterators::MessageIteratorWithId

*Struct*

An iterator that yields any unread messages (and their IDs) from a [`MessageReader`](super::MessageReader) or [`MessageCursor`].

**Generic Parameters:**
- 'a
- M

**Methods:**

- `fn new(reader: &'a  mut MessageCursor<M>, messages: &'a Messages<M>) -> Self` - Creates a new iterator that yields any `messages` that have not yet been seen by `reader`.
- `fn without_id(self: Self) -> MessageIterator<'a, M>` - Iterate over only the messages.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`



## bevy_ecs::message::iterators::MessageParIter

*Struct*

A parallel iterator over `Message`s.

**Generic Parameters:**
- 'a
- M

**Methods:**

- `fn new(reader: &'a  mut MessageCursor<M>, messages: &'a Messages<M>) -> Self` - Creates a new parallel iterator over `messages` that have not yet been seen by `reader`.
- `fn batching_strategy(self: Self, strategy: BatchingStrategy) -> Self` - Changes the batching strategy used when iterating.
- `fn for_each<FN>(self: Self, func: FN)` - Runs the provided closure for each unread message in parallel.
- `fn for_each_with_id<FN>(self: Self, func: FN)` - Runs the provided closure for each unread message in parallel, like [`for_each`](Self::for_each),
- `fn len(self: &Self) -> usize` - Returns the number of [`Message`]s to be iterated.
- `fn is_empty(self: &Self) -> bool` - Returns [`true`] if there are no messages remaining in this iterator.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



