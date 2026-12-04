**bevy_ecs > entity > unique_slice > UniqueEntityEquivalentSlice**

# Module: entity::unique_slice::UniqueEntityEquivalentSlice

## Contents

**Functions**

- [`chunk_by`](#chunk_by) - Returns an iterator over the slice producing non-overlapping runs
- [`chunk_by_mut`](#chunk_by_mut) - Returns an iterator over the slice producing non-overlapping mutable
- [`chunks`](#chunks) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- [`chunks_exact`](#chunks_exact) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- [`chunks_exact_mut`](#chunks_exact_mut) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- [`chunks_mut`](#chunks_mut) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- [`iter`](#iter) - Returns an iterator over the slice.
- [`rchunks`](#rchunks) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
- [`rchunks_exact`](#rchunks_exact) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
- [`rchunks_exact_mut`](#rchunks_exact_mut) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
- [`rchunks_mut`](#rchunks_mut) - Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
- [`rsplit`](#rsplit) - Returns an iterator over subslices separated by elements that match
- [`rsplit_mut`](#rsplit_mut) - Returns an iterator over mutable subslices separated by elements that
- [`rsplitn`](#rsplitn) - Returns an iterator over subslices separated by elements that match
- [`rsplitn_mut`](#rsplitn_mut) - Returns an iterator over subslices separated by elements that match
- [`split`](#split) - Returns an iterator over subslices separated by elements that match
- [`split_inclusive`](#split_inclusive) - Returns an iterator over subslices separated by elements that match
- [`split_inclusive_mut`](#split_inclusive_mut) - Returns an iterator over mutable subslices separated by elements that
- [`split_mut`](#split_mut) - Returns an iterator over mutable subslices separated by elements that
- [`splitn`](#splitn) - Returns an iterator over subslices separated by elements that match
- [`splitn_mut`](#splitn_mut) - Returns an iterator over mutable subslices separated by elements that match
- [`windows`](#windows) - Returns an iterator over all contiguous windows of length

---

## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::chunk_by

*Function*

Returns an iterator over the slice producing non-overlapping runs
of elements using the predicate to separate them.

Equivalent to [`[T]::chunk_by`].

[`[T]::chunk_by`]: `slice::chunk_by`

```rust
fn chunk_by<F>(self: &Self, pred: F) -> ChunkBy<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::chunk_by_mut

*Function*

Returns an iterator over the slice producing non-overlapping mutable
runs of elements using the predicate to separate them.

Equivalent to [`[T]::chunk_by_mut`].

[`[T]::chunk_by_mut`]: `slice::chunk_by_mut`

```rust
fn chunk_by_mut<F>(self: & mut Self, pred: F) -> ChunkByMut<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::chunks

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
beginning of the slice.

Equivalent to [`[T]::chunks`].

[`[T]::chunks`]: `slice::chunks`

```rust
fn chunks(self: &Self, chunk_size: usize) -> Chunks<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::chunks_exact

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
beginning of the slice.

Equivalent to [`[T]::chunks_exact`].

[`[T]::chunks_exact`]: `slice::chunks_exact`

```rust
fn chunks_exact(self: &Self, chunk_size: usize) -> ChunksExact<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::chunks_exact_mut

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
beginning of the slice.

Equivalent to [`[T]::chunks_exact_mut`].

[`[T]::chunks_exact_mut`]: `slice::chunks_exact_mut`

```rust
fn chunks_exact_mut(self: & mut Self, chunk_size: usize) -> ChunksExactMut<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::chunks_mut

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
beginning of the slice.

Equivalent to [`[T]::chunks_mut`].

[`[T]::chunks_mut`]: `slice::chunks_mut`

```rust
fn chunks_mut(self: & mut Self, chunk_size: usize) -> ChunksMut<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::iter

*Function*

Returns an iterator over the slice.

```rust
fn iter(self: &Self) -> Iter<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rchunks

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
of the slice.

Equivalent to [`[T]::rchunks`].

[`[T]::rchunks`]: `slice::rchunks`

```rust
fn rchunks(self: &Self, chunk_size: usize) -> RChunks<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rchunks_exact

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the
end of the slice.

Equivalent to [`[T]::rchunks_exact`].

[`[T]::rchunks_exact`]: `slice::rchunks_exact`

```rust
fn rchunks_exact(self: &Self, chunk_size: usize) -> RChunksExact<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rchunks_exact_mut

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
of the slice.

Equivalent to [`[T]::rchunks_exact_mut`].

[`[T]::rchunks_exact_mut`]: `slice::rchunks_exact_mut`

```rust
fn rchunks_exact_mut(self: & mut Self, chunk_size: usize) -> RChunksExactMut<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rchunks_mut

*Function*

Returns an iterator over `chunk_size` elements of the slice at a time, starting at the end
of the slice.

Equivalent to [`[T]::rchunks_mut`].

[`[T]::rchunks_mut`]: `slice::rchunks_mut`

```rust
fn rchunks_mut(self: & mut Self, chunk_size: usize) -> RChunksMut<T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rsplit

*Function*

Returns an iterator over subslices separated by elements that match
`pred`, starting at the end of the slice and working backwards.

Equivalent to [`[T]::rsplit`].

[`[T]::rsplit`]: `slice::rsplit`

```rust
fn rsplit<F>(self: &Self, pred: F) -> RSplit<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rsplit_mut

*Function*

Returns an iterator over mutable subslices separated by elements that
match `pred`, starting at the end of the slice and working
backwards.

Equivalent to [`[T]::rsplit_mut`].

[`[T]::rsplit_mut`]: `slice::rsplit_mut`

```rust
fn rsplit_mut<F>(self: & mut Self, pred: F) -> RSplitMut<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rsplitn

*Function*

Returns an iterator over subslices separated by elements that match
`pred` limited to returning at most `n` items.

Equivalent to [`[T]::rsplitn`].

[`[T]::rsplitn`]: `slice::rsplitn`

```rust
fn rsplitn<F>(self: &Self, n: usize, pred: F) -> RSplitN<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::rsplitn_mut

*Function*

Returns an iterator over subslices separated by elements that match
`pred` limited to returning at most `n` items.

Equivalent to [`[T]::rsplitn_mut`].

[`[T]::rsplitn_mut`]: `slice::rsplitn_mut`

```rust
fn rsplitn_mut<F>(self: & mut Self, n: usize, pred: F) -> RSplitNMut<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::split

*Function*

Returns an iterator over subslices separated by elements that match
`pred`.

Equivalent to [`[T]::split`].

[`[T]::split`]: `slice::split`

```rust
fn split<F>(self: &Self, pred: F) -> Split<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::split_inclusive

*Function*

Returns an iterator over subslices separated by elements that match
`pred`.

Equivalent to [`[T]::split_inclusive`].

[`[T]::split_inclusive`]: `slice::split_inclusive`

```rust
fn split_inclusive<F>(self: &Self, pred: F) -> SplitInclusive<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::split_inclusive_mut

*Function*

Returns an iterator over mutable subslices separated by elements that
match `pred`.

Equivalent to [`[T]::split_inclusive_mut`].

[`[T]::split_inclusive_mut`]: `slice::split_inclusive_mut`

```rust
fn split_inclusive_mut<F>(self: & mut Self, pred: F) -> SplitInclusiveMut<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::split_mut

*Function*

Returns an iterator over mutable subslices separated by elements that
match `pred`.

Equivalent to [`[T]::split_mut`].

[`[T]::split_mut`]: `slice::split_mut`

```rust
fn split_mut<F>(self: & mut Self, pred: F) -> SplitMut<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::splitn

*Function*

Returns an iterator over subslices separated by elements that match
`pred`, limited to returning at most `n` items.

Equivalent to [`[T]::splitn`].

[`[T]::splitn`]: `slice::splitn`

```rust
fn splitn<F>(self: &Self, n: usize, pred: F) -> SplitN<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::splitn_mut

*Function*

Returns an iterator over mutable subslices separated by elements that match
`pred`, limited to returning at most `n` items.

Equivalent to [`[T]::splitn_mut`].

[`[T]::splitn_mut`]: `slice::splitn_mut`

```rust
fn splitn_mut<F>(self: & mut Self, n: usize, pred: F) -> SplitNMut<F, T>
```



## bevy_ecs::entity::unique_slice::UniqueEntityEquivalentSlice::windows

*Function*

Returns an iterator over all contiguous windows of length
`size`.

Equivalent to [`[T]::windows`].

[`[T]::windows`]: `slice::windows`

```rust
fn windows(self: &Self, size: usize) -> Windows<T>
```



