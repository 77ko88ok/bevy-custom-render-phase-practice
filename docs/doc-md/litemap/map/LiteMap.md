**litemap > map > LiteMap**

# Module: map::LiteMap

## Contents

**Functions**

- [`from_sorted_store_unchecked`](#from_sorted_store_unchecked) - Construct a new [`LiteMap`] using the given values
- [`get`](#get) - Get the value associated with `key`, if it exists.
- [`get_indexed`](#get_indexed) - Get the key-value pair residing at a particular index
- [`is_empty`](#is_empty) - Whether the [`LiteMap`] is empty
- [`len`](#len) - The number of elements in the [`LiteMap`]

---

## litemap::map::LiteMap::from_sorted_store_unchecked

*Function*

Construct a new [`LiteMap`] using the given values

The store must be sorted and have no duplicate keys.

```rust
fn from_sorted_store_unchecked(values: S) -> Self
```



## litemap::map::LiteMap::get

*Function*

Get the value associated with `key`, if it exists.

```rust
use litemap::LiteMap;

let mut map = LiteMap::new_vec();
map.insert(1, "one");
map.insert(2, "two");
assert_eq!(map.get(&1), Some(&"one"));
assert_eq!(map.get(&3), None);
```

```rust
fn get<Q>(self: &Self, key: &Q) -> Option<&V>
```



## litemap::map::LiteMap::get_indexed

*Function*

Get the key-value pair residing at a particular index

In most cases, prefer [`LiteMap::get()`] over this method.

```rust
fn get_indexed(self: &Self, index: usize) -> Option<(&K, &V)>
```



## litemap::map::LiteMap::is_empty

*Function*

Whether the [`LiteMap`] is empty

```rust
fn is_empty(self: &Self) -> bool
```



## litemap::map::LiteMap::len

*Function*

The number of elements in the [`LiteMap`]

```rust
fn len(self: &Self) -> usize
```



