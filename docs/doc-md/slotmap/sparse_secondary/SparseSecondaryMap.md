**slotmap > sparse_secondary > SparseSecondaryMap**

# Module: sparse_secondary::SparseSecondaryMap

## Contents

**Functions**

- [`drain`](#drain) - Clears the slot map, returning all key-value pairs in an arbitrary order
- [`entry`](#entry) - Gets the given key's corresponding [`Entry`] in the map for in-place
- [`iter`](#iter) - An iterator visiting all key-value pairs in an arbitrary order. The
- [`iter_mut`](#iter_mut) - An iterator visiting all key-value pairs in an arbitrary order, with
- [`keys`](#keys) - An iterator visiting all keys in an arbitrary order. The iterator
- [`values`](#values) - An iterator visiting all values in an arbitrary order. The iterator
- [`values_mut`](#values_mut) - An iterator visiting all values mutably in an arbitrary order. The

---

## slotmap::sparse_secondary::SparseSecondaryMap::drain

*Function*

Clears the slot map, returning all key-value pairs in an arbitrary order
as an iterator. Keeps the allocated memory for reuse.

When the iterator is dropped all elements in the slot map are removed,
even if the iterator was not fully consumed. If the iterator is not
dropped (using e.g. [`std::mem::forget`]), only the elements that were
iterated over are removed.

# Examples

```
# use slotmap::*;
# use std::iter::FromIterator;
let mut sm = SlotMap::new();
let k = sm.insert(0);
let mut sec = SparseSecondaryMap::new();
sec.insert(k, 1);
let v: Vec<_> = sec.drain().collect();
assert_eq!(sec.len(), 0);
assert_eq!(v, vec![(k, 1)]);
```

```rust
fn drain(self: & mut Self) -> Drain<K, V>
```



## slotmap::sparse_secondary::SparseSecondaryMap::entry

*Function*

Gets the given key's corresponding [`Entry`] in the map for in-place
manipulation. May return [`None`] if the key was removed from the
originating slot map.

# Examples

```
# use slotmap::*;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();
let k = sm.insert(1);
let v = sec.entry(k).unwrap().or_insert(10);
assert_eq!(*v, 10);
```

```rust
fn entry(self: & mut Self, key: K) -> Option<Entry<K, V>>
```



## slotmap::sparse_secondary::SparseSecondaryMap::iter

*Function*

An iterator visiting all key-value pairs in an arbitrary order. The
iterator element type is `(K, &'a V)`.

This function must iterate over all slots, empty or not. In the face of
many deleted elements it can be inefficient.

# Examples

```
# use slotmap::*;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();
let k0 = sm.insert(0); sec.insert(k0, 10);
let k1 = sm.insert(1); sec.insert(k1, 11);
let k2 = sm.insert(2); sec.insert(k2, 12);

for (k, v) in sec.iter() {
    println!("key: {:?}, val: {}", k, v);
}
```

```rust
fn iter(self: &Self) -> Iter<K, V>
```



## slotmap::sparse_secondary::SparseSecondaryMap::iter_mut

*Function*

An iterator visiting all key-value pairs in an arbitrary order, with
mutable references to the values. The iterator element type is
`(K, &'a mut V)`.

This function must iterate over all slots, empty or not. In the face of
many deleted elements it can be inefficient.

# Examples

```
# use slotmap::*;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();
let k0 = sm.insert(1); sec.insert(k0, 10);
let k1 = sm.insert(2); sec.insert(k1, 20);
let k2 = sm.insert(3); sec.insert(k2, 30);

for (k, v) in sec.iter_mut() {
    if k != k1 {
        *v *= -1;
    }
}

assert_eq!(sec[k0], -10);
assert_eq!(sec[k1], 20);
assert_eq!(sec[k2], -30);
```

```rust
fn iter_mut(self: & mut Self) -> IterMut<K, V>
```



## slotmap::sparse_secondary::SparseSecondaryMap::keys

*Function*

An iterator visiting all keys in an arbitrary order. The iterator
element type is `K`.

This function must iterate over all slots, empty or not. In the face of
many deleted elements it can be inefficient.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();
let k0 = sm.insert(1); sec.insert(k0, 10);
let k1 = sm.insert(2); sec.insert(k1, 20);
let k2 = sm.insert(3); sec.insert(k2, 30);
let keys: HashSet<_> = sec.keys().collect();
let check: HashSet<_> = vec![k0, k1, k2].into_iter().collect();
assert_eq!(keys, check);
```

```rust
fn keys(self: &Self) -> Keys<K, V>
```



## slotmap::sparse_secondary::SparseSecondaryMap::values

*Function*

An iterator visiting all values in an arbitrary order. The iterator
element type is `&'a V`.

This function must iterate over all slots, empty or not. In the face of
many deleted elements it can be inefficient.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();
let k0 = sm.insert(1); sec.insert(k0, 10);
let k1 = sm.insert(2); sec.insert(k1, 20);
let k2 = sm.insert(3); sec.insert(k2, 30);
let values: HashSet<_> = sec.values().collect();
let check: HashSet<_> = vec![&10, &20, &30].into_iter().collect();
assert_eq!(values, check);
```

```rust
fn values(self: &Self) -> Values<K, V>
```



## slotmap::sparse_secondary::SparseSecondaryMap::values_mut

*Function*

An iterator visiting all values mutably in an arbitrary order. The
iterator element type is `&'a mut V`.

This function must iterate over all slots, empty or not. In the face of
many deleted elements it can be inefficient.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();
sec.insert(sm.insert(1), 10);
sec.insert(sm.insert(2), 20);
sec.insert(sm.insert(3), 30);
sec.values_mut().for_each(|n| { *n *= 3 });
let values: HashSet<_> = sec.into_iter().map(|(_k, v)| v).collect();
let check: HashSet<_> = vec![30, 60, 90].into_iter().collect();
assert_eq!(values, check);
```

```rust
fn values_mut(self: & mut Self) -> ValuesMut<K, V>
```



