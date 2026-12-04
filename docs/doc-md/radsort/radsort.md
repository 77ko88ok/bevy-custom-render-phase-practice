**radsort**

# Module: radsort

## Contents

**Modules**

- [`unopt`](#unopt) - Sorting functions which don't use optimizations based on the values

**Functions**

- [`sort`](#sort) - Sorts the slice.
- [`sort_by_cached_key`](#sort_by_cached_key) - Sorts the slice indirectly, using a key extraction function and caching the keys.
- [`sort_by_key`](#sort_by_key) - Sorts the slice using a key extraction function.

**Traits**

- [`Key`](#key) - Types which can be used as sorting keys.

---

## radsort::Key

*Trait*

Types which can be used as sorting keys.

Implemented for all scalar types and their tuples.

Slices of types for which `Key` is implemented can be sorted directly using
[`sort`]. Slices of other types can be sorted using [`sort_by_key`] with a
key extraction function.

[`sort`]: fn.sort.html
[`sort_by_key`]: fn.sort_by_key.html



## radsort::sort

*Function*

Sorts the slice.

Slice elements can be any scalar type. See [`Key`] for a full list.

This sort is stable (i.e., does not reorder equal elements) and `O(w n)`,
where `w` is the size of the key in bytes.

Allocates temporary storage the size of the slice.

# Examples
```rust
let mut data = [5i32, -1, 3, 15, -42];

radsort::sort(&mut data);

assert_eq!(data, [-42, -1, 3, 5, 15]);
```
[`Key`]: trait.Key.html

```rust
fn sort<T>(slice: & mut [T])
```



## radsort::sort_by_cached_key

*Function*

Sorts the slice indirectly, using a key extraction function and caching the keys.

Key can be any scalar type. See [`Key`] for a full list.

This sort is stable (i.e., does not reorder equal elements) and
`O(m n + w n)`, where the key function is `O(m)`.

This function can be significantly faster for sorting by an expensive key
function or for sorting large elements. The keys are extracted, sorted, and
then the elements of the slice are reordered in-place. This saves CPU cycles
in case of an expensive key function and saves memory bandwidth in case of
large elements.

For sorting small elements by simple key functions (e.g., functions that are
property accesses or basic operations), [`sort_by_key`] is likely to be
faster.

In the worst case, allocates temporary storage in a `Vec<(K, usize)>` twice
the length of the slice.

# Examples

```rust
let mut data = ["-6", "2", "15", "-1", "0"];

radsort::sort_by_cached_key(&mut data, |s| s.parse::<i32>().unwrap());

assert_eq!(data, ["-6", "-1", "0", "2", "15"]);
```

[`Key`]: ./trait.Key.html
[`sort_by_key`]: fn.sort_by_key.html

```rust
fn sort_by_cached_key<T, F, K>(slice: & mut [T], key_fn: F)
```



## radsort::sort_by_key

*Function*

Sorts the slice using a key extraction function.

Key can be any scalar type. See [`Key`] for a full list.

This sort is stable (i.e., does not reorder equal elements) and `O(w m n)`,
where the key function is `O(m)` and `w` is the size of the key in bytes.

Allocates temporary storage the size of the slice.

See [`sort_by_cached_key`] if you use expensive key function or if you need
to sort large elements.

# Panics

Can panic if the key function returns different keys for the same element
when called repeatedly. The panic is on a best-effort basis. In case of
panic, the order of elements in the slice is not specified.

# Examples

```rust
let mut friends = ["Punchy", "Isabelle", "Sly", "Puddles", "Gladys"];

// sort by the length of the string in bytes
radsort::sort_by_key(&mut friends, |s| s.len());

assert_eq!(friends, ["Sly", "Punchy", "Gladys", "Puddles", "Isabelle"]);
```

[`Key`]: trait.Key.html
[`sort_by_cached_key`]: fn.sort_by_cached_key.html

```rust
fn sort_by_key<T, F, K>(slice: & mut [T], key_fn: F)
```



## Module: unopt

Sorting functions which don't use optimizations based on the values
of the keys. Useful for benchmarks and consistent performance.

For each digit (byte) of the key, `radsort` reorders the slice once.
Functions in the crate root sort only by the bytes which differ between the
keys. This can lead to large differences in sorting time, based on the
values in the slice.

For example, sorting `u32` all less than `u8::MAX` will sort only by
the least significant byte and skip the three most significant bytes,
which are zero; this cuts the sorting time to roughly one quarter, plus
the overhead of analyzing the keys.

Unlike functions in the crate root, functions in this module don't use
this optimization and sort by all bytes of the key. This leads to worse but
more consistent performance. The effects of the CPU cache will still play a
role, but at least the number of executed instructions will not depend on
the values in the slice, only on the length of the slice and the width of
the key type.



