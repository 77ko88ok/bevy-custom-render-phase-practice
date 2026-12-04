**bevy_ecs > hierarchy > Children**

# Module: hierarchy::Children

## Contents

**Functions**

- [`sort_by`](#sort_by) - Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- [`sort_by_cached_key`](#sort_by_cached_key) - Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- [`sort_by_key`](#sort_by_key) - Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- [`sort_unstable_by`](#sort_unstable_by) - Sorts children [unstably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
- [`sort_unstable_by_key`](#sort_unstable_by_key) - Sorts children [unstably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)

---

## bevy_ecs::hierarchy::Children::sort_by

*Function*

Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
in place using the provided comparator function.

For the underlying implementation, see [`slice::sort_by`].

For the unstable version, see [`sort_unstable_by`](Children::sort_unstable_by).

See also [`sort_by_key`](Children::sort_by_key), [`sort_by_cached_key`](Children::sort_by_cached_key).

```rust
fn sort_by<F>(self: & mut Self, compare: F)
```



## bevy_ecs::hierarchy::Children::sort_by_cached_key

*Function*

Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
in place using the provided key extraction function. Only evaluates each key at most
once per sort, caching the intermediate results in memory.

For the underlying implementation, see [`slice::sort_by_cached_key`].

See also [`sort_by`](Children::sort_by), [`sort_by_key`](Children::sort_by_key).

```rust
fn sort_by_cached_key<K, F>(self: & mut Self, compare: F)
```



## bevy_ecs::hierarchy::Children::sort_by_key

*Function*

Sorts children [stably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
in place using the provided key extraction function.

For the underlying implementation, see [`slice::sort_by_key`].

For the unstable version, see [`sort_unstable_by_key`](Children::sort_unstable_by_key).

See also [`sort_by`](Children::sort_by), [`sort_by_cached_key`](Children::sort_by_cached_key).

```rust
fn sort_by_key<K, F>(self: & mut Self, compare: F)
```



## bevy_ecs::hierarchy::Children::sort_unstable_by

*Function*

Sorts children [unstably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
in place using the provided comparator function.

For the underlying implementation, see [`slice::sort_unstable_by`].

For the stable version, see [`sort_by`](Children::sort_by).

See also [`sort_unstable_by_key`](Children::sort_unstable_by_key).

```rust
fn sort_unstable_by<F>(self: & mut Self, compare: F)
```



## bevy_ecs::hierarchy::Children::sort_unstable_by_key

*Function*

Sorts children [unstably](https://en.wikipedia.org/wiki/Sorting_algorithm#Stability)
in place using the provided key extraction function.

For the underlying implementation, see [`slice::sort_unstable_by_key`].

For the stable version, see [`sort_by_key`](Children::sort_by_key).

See also [`sort_unstable_by`](Children::sort_unstable_by).

```rust
fn sort_unstable_by_key<K, F>(self: & mut Self, compare: F)
```



