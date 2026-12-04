**indexmap > map > raw_entry_v1 > RawOccupiedEntryMut**

# Module: map::raw_entry_v1::RawOccupiedEntryMut

## Contents

**Functions**

- [`index`](#index) - Return the index of the key-value pair
- [`into_mut`](#into_mut) - Converts into a mutable reference to the entry's value in the map,
- [`shift_remove`](#shift_remove) - Remove the key, value pair stored in the map for this entry, and return the value.
- [`shift_remove_entry`](#shift_remove_entry) - Remove and return the key, value pair stored in the map for this entry
- [`swap_remove`](#swap_remove) - Remove the key, value pair stored in the map for this entry, and return the value.
- [`swap_remove_entry`](#swap_remove_entry) - Remove and return the key, value pair stored in the map for this entry

---

## indexmap::map::raw_entry_v1::RawOccupiedEntryMut::index

*Function*

Return the index of the key-value pair

```rust
fn index(self: &Self) -> usize
```



## indexmap::map::raw_entry_v1::RawOccupiedEntryMut::into_mut

*Function*

Converts into a mutable reference to the entry's value in the map,
with a lifetime bound to the map itself.

```rust
fn into_mut(self: Self) -> &'a  mut V
```



## indexmap::map::raw_entry_v1::RawOccupiedEntryMut::shift_remove

*Function*

Remove the key, value pair stored in the map for this entry, and return the value.

Like [`Vec::remove`][alloc::vec::Vec::remove], the pair is removed by shifting all of the
elements that follow it, preserving their relative order.
**This perturbs the index of all of those elements!**

Computes in **O(n)** time (average).

```rust
fn shift_remove(self: Self) -> V
```



## indexmap::map::raw_entry_v1::RawOccupiedEntryMut::shift_remove_entry

*Function*

Remove and return the key, value pair stored in the map for this entry

Like [`Vec::remove`][alloc::vec::Vec::remove], the pair is removed by shifting all of the
elements that follow it, preserving their relative order.
**This perturbs the index of all of those elements!**

Computes in **O(n)** time (average).

```rust
fn shift_remove_entry(self: Self) -> (K, V)
```



## indexmap::map::raw_entry_v1::RawOccupiedEntryMut::swap_remove

*Function*

Remove the key, value pair stored in the map for this entry, and return the value.

Like [`Vec::swap_remove`][alloc::vec::Vec::swap_remove], the pair is removed by swapping it
with the last element of the map and popping it off.
**This perturbs the position of what used to be the last element!**

Computes in **O(1)** time (average).

```rust
fn swap_remove(self: Self) -> V
```



## indexmap::map::raw_entry_v1::RawOccupiedEntryMut::swap_remove_entry

*Function*

Remove and return the key, value pair stored in the map for this entry

Like [`Vec::swap_remove`][alloc::vec::Vec::swap_remove], the pair is removed by swapping it
with the last element of the map and popping it off.
**This perturbs the position of what used to be the last element!**

Computes in **O(1)** time (average).

```rust
fn swap_remove_entry(self: Self) -> (K, V)
```



