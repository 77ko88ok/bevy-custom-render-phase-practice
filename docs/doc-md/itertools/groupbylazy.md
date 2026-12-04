**itertools > groupbylazy**

# Module: groupbylazy

## Contents

**Structs**

- [`Chunk`](#chunk) - An iterator for the elements in a single chunk.
- [`ChunkBy`](#chunkby) - `ChunkBy` is the storage for the lazy grouping operation.
- [`Chunks`](#chunks) - An iterator that yields the Chunk iterators.
- [`Group`](#group) - An iterator for the elements in a single group.
- [`Groups`](#groups) - An iterator that yields the Group iterators.
- [`IntoChunks`](#intochunks) - `ChunkLazy` is the storage for a lazy chunking operation.

**Type Aliases**

- [`GroupBy`](#groupby) - See [`ChunkBy`](crate::structs::ChunkBy).

---

## itertools::groupbylazy::Chunk

*Struct*

An iterator for the elements in a single chunk.

Iterator element type is `I::Item`.

**Generic Parameters:**
- 'a
- I

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## itertools::groupbylazy::ChunkBy

*Struct*

`ChunkBy` is the storage for the lazy grouping operation.

If the groups are consumed in their original order, or if each
group is dropped without keeping it around, then `ChunkBy` uses
no allocations. It needs allocations only if several group iterators
are alive at the same time.

This type implements [`IntoIterator`] (it is **not** an iterator
itself), because the group iterators need to borrow from this
value. It should be stored in a local variable or temporary and
iterated.

See [`.chunk_by()`](crate::Itertools::chunk_by) for more information.

**Generic Parameters:**
- K
- I
- F



## itertools::groupbylazy::Chunks

*Struct*

An iterator that yields the Chunk iterators.

Iterator element type is `Chunk`.

See [`.chunks()`](crate::Itertools::chunks) for more information.

**Generic Parameters:**
- 'a
- I

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::groupbylazy::Group

*Struct*

An iterator for the elements in a single group.

Iterator element type is `I::Item`.

**Generic Parameters:**
- 'a
- K
- I
- F

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Drop**
  - `fn drop(self: & mut Self)`



## itertools::groupbylazy::GroupBy

*Type Alias*: `ChunkBy<K, I, F>`

See [`ChunkBy`](crate::structs::ChunkBy).



## itertools::groupbylazy::Groups

*Struct*

An iterator that yields the Group iterators.

Iterator element type is `(K, Group)`:
the group's key `K` and the group's iterator.

See [`.chunk_by()`](crate::Itertools::chunk_by) for more information.

**Generic Parameters:**
- 'a
- K
- I
- F

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## itertools::groupbylazy::IntoChunks

*Struct*

`ChunkLazy` is the storage for a lazy chunking operation.

`IntoChunks` behaves just like `ChunkBy`: it is iterable, and
it only buffers if several chunk iterators are alive at the same time.

This type implements [`IntoIterator`] (it is **not** an iterator
itself), because the chunk iterators need to borrow from this
value. It should be stored in a local variable or temporary and
iterated.

Iterator element type is `Chunk`, each chunk's iterator.

See [`.chunks()`](crate::Itertools::chunks) for more information.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



