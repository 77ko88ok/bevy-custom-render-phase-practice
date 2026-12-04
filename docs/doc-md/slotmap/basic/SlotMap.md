**slotmap > basic > SlotMap**

# Module: basic::SlotMap

## Contents

**Functions**

- [`detach`](#detach) - Temporarily removes a key from the slot map, returning the value at the
- [`drain`](#drain) - Clears the slot map, returning all key-value pairs in an arbitrary order
- [`iter`](#iter) - An iterator visiting all key-value pairs in an arbitrary order. The
- [`iter_mut`](#iter_mut) - An iterator visiting all key-value pairs in an arbitrary order, with
- [`keys`](#keys) - An iterator visiting all keys in an arbitrary order. The iterator
- [`reattach`](#reattach) - Reattaches a previously detached key with a new value. See
- [`values`](#values) - An iterator visiting all values in an arbitrary order. The iterator
- [`values_mut`](#values_mut) - An iterator visiting all values mutably in an arbitrary order. The

---

## slotmap::basic::SlotMap::detach

*Function*

Temporarily removes a key from the slot map, returning the value at the
key if the key was not previously removed.

The key becomes invalid and cannot be used until
[`reattach`](Self::reattach) is called with that key and a new value.

Unfortunately, detached keys become permanently removed in a
deserialized copy if the slot map is serialized while they are detached.
Preserving detached keys across serialization is a possible future
enhancement, you must not rely on this behavior.

# Examples

```
# use slotmap::*;
let mut sm = SlotMap::new();
let key = sm.insert(42);
assert_eq!(sm.detach(key), Some(42));
assert_eq!(sm.get(key), None);
sm.reattach(key, 100);
assert_eq!(sm.get(key), Some(&100));
```

```rust
fn detach(self: & mut Self, key: K) -> Option<V>
```



## slotmap::basic::SlotMap::drain

*Function*

Clears the slot map, returning all key-value pairs in an arbitrary order
as an iterator. Keeps the allocated memory for reuse.

When the iterator is dropped all elements in the slot map are removed,
even if the iterator was not fully consumed. If the iterator is not
dropped (using e.g. [`std::mem::forget`]), only the elements that were
iterated over are removed.

This function must iterate over all slots, empty or not. In the face of
many deleted elements it can be inefficient.

# Examples

```
# use slotmap::*;
let mut sm = SlotMap::new();
let k = sm.insert(0);
let v: Vec<_> = sm.drain().collect();
assert_eq!(sm.len(), 0);
assert_eq!(v, vec![(k, 0)]);
```

```rust
fn drain(self: & mut Self) -> Drain<K, V>
```



## slotmap::basic::SlotMap::iter

*Function*

An iterator visiting all key-value pairs in an arbitrary order. The
iterator element type is `(K, &'a V)`.

This function must iterate over all slots, empty or not. In the face of
many deleted elements it can be inefficient.

# Examples

```
# use slotmap::*;
let mut sm = SlotMap::new();
let k0 = sm.insert(0);
let k1 = sm.insert(1);
let k2 = sm.insert(2);

for (k, v) in sm.iter() {
    println!("key: {:?}, val: {}", k, v);
}
```

```rust
fn iter(self: &Self) -> Iter<K, V>
```



## slotmap::basic::SlotMap::iter_mut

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
let k0 = sm.insert(10);
let k1 = sm.insert(20);
let k2 = sm.insert(30);

for (k, v) in sm.iter_mut() {
    if k != k1 {
        *v *= -1;
    }
}

assert_eq!(sm[k0], -10);
assert_eq!(sm[k1], 20);
assert_eq!(sm[k2], -30);
```

```rust
fn iter_mut(self: & mut Self) -> IterMut<K, V>
```



## slotmap::basic::SlotMap::keys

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
let k0 = sm.insert(10);
let k1 = sm.insert(20);
let k2 = sm.insert(30);
let keys: HashSet<_> = sm.keys().collect();
let check: HashSet<_> = vec![k0, k1, k2].into_iter().collect();
assert_eq!(keys, check);
```

```rust
fn keys(self: &Self) -> Keys<K, V>
```



## slotmap::basic::SlotMap::reattach

*Function*

Reattaches a previously detached key with a new value. See
[`detach`](Self::detach) for details.

# Panics

Panics if the key is not detached.

# Examples
```
# use slotmap::*;
let mut sm = SlotMap::new();
let key = sm.insert(42);
assert_eq!(sm.detach(key), Some(42));
assert_eq!(sm.get(key), None);
sm.reattach(key, 100);
assert_eq!(sm.get(key), Some(&100));
```

```rust
fn reattach(self: & mut Self, detached_key: K, value: V)
```



## slotmap::basic::SlotMap::values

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
let k0 = sm.insert(10);
let k1 = sm.insert(20);
let k2 = sm.insert(30);
let values: HashSet<_> = sm.values().collect();
let check: HashSet<_> = vec![&10, &20, &30].into_iter().collect();
assert_eq!(values, check);
```

```rust
fn values(self: &Self) -> Values<K, V>
```



## slotmap::basic::SlotMap::values_mut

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
sm.insert(1);
sm.insert(2);
sm.insert(3);
sm.values_mut().for_each(|n| { *n *= 3 });
let values: HashSet<_> = sm.into_iter().map(|(_k, v)| v).collect();
let check: HashSet<_> = vec![3, 6, 9].into_iter().collect();
assert_eq!(values, check);
```

```rust
fn values_mut(self: & mut Self) -> ValuesMut<K, V>
```



