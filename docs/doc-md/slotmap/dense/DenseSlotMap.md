**slotmap > dense > DenseSlotMap**

# Module: dense::DenseSlotMap

## Contents

**Functions**

- [`detach`](#detach) - Temporarily removes a key from the slot map, returning the value at the
- [`drain`](#drain) - Clears the slot map, returning all key-value pairs in an arbitrary order
- [`iter`](#iter) - An iterator visiting all key-value pairs in an arbitrary order. The
- [`iter_mut`](#iter_mut) - An iterator visiting all key-value pairs in an arbitrary order, with
- [`keys`](#keys) - An iterator visiting all keys in an arbitrary order. The iterator
- [`keys_as_slice`](#keys_as_slice) - Returns a slice containing all keys in the slot map in an arbitrary
- [`reattach`](#reattach) - Reattaches a previously detached key with a new value. See
- [`values`](#values) - An iterator visiting all values in an arbitrary order. The iterator
- [`values_as_slice`](#values_as_slice) - Returns a slice containing all values in the slot map in an arbitrary
- [`values_mut`](#values_mut) - An iterator visiting all values mutably in an arbitrary order. The

---

## slotmap::dense::DenseSlotMap::detach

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
let mut sm = DenseSlotMap::new();
let key = sm.insert(42);
assert_eq!(sm.detach(key), Some(42));
assert_eq!(sm.get(key), None);
sm.reattach(key, 100);
assert_eq!(sm.get(key), Some(&100));
```

```rust
fn detach(self: & mut Self, key: K) -> Option<V>
```



## slotmap::dense::DenseSlotMap::drain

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
let mut sm = DenseSlotMap::new();
let k = sm.insert(0);
let v: Vec<_> = sm.drain().collect();
assert_eq!(sm.len(), 0);
assert_eq!(v, vec![(k, 0)]);
```

```rust
fn drain(self: & mut Self) -> Drain<K, V>
```



## slotmap::dense::DenseSlotMap::iter

*Function*

An iterator visiting all key-value pairs in an arbitrary order. The
iterator element type is `(K, &'a V)`.

# Examples

```
# use slotmap::*;
let mut sm = DenseSlotMap::new();
let k0 = sm.insert(0);
let k1 = sm.insert(1);
let k2 = sm.insert(2);

let mut it = sm.iter();
for (k, v) in sm.iter() {
    println!("key: {:?}, val: {}", k, v);
}
```

```rust
fn iter(self: &Self) -> Iter<K, V>
```



## slotmap::dense::DenseSlotMap::iter_mut

*Function*

An iterator visiting all key-value pairs in an arbitrary order, with
mutable references to the values. The iterator element type is
`(K, &'a mut V)`.

# Examples

```
# use slotmap::*;
let mut sm = DenseSlotMap::new();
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



## slotmap::dense::DenseSlotMap::keys

*Function*

An iterator visiting all keys in an arbitrary order. The iterator
element type is K.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = DenseSlotMap::new();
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



## slotmap::dense::DenseSlotMap::keys_as_slice

*Function*

Returns a slice containing all keys in the slot map in an arbitrary
order (but in the same order as
[`values_as_slice`](Self::values_as_slice)).

# Examples

```
# use slotmap::*;
let mut sm = DenseSlotMap::new();
let k1 = sm.insert(1);
let k2 = sm.insert(2);
sm.remove(k1);
sm.insert(3);
let key_slice = sm.keys_as_slice();
// The order is arbitrary, but we can check if the keys are present.
assert!(key_slice.contains(&k2));
assert_eq!(key_slice.len(), 2);
// The keys correspond to the values.
assert_eq!(sm.values_as_slice()[0], sm[key_slice[0]]);
```

```rust
fn keys_as_slice(self: &Self) -> &[K]
```



## slotmap::dense::DenseSlotMap::reattach

*Function*

Reattaches a previously detached key with a new value. See
[`detach`](Self::detach) for details.

# Panics

Panics if the key is not detached or if the slot map is full.

# Examples
```
# use slotmap::*;
let mut sm = DenseSlotMap::new();
let key = sm.insert(42);
assert_eq!(sm.detach(key), Some(42));
assert_eq!(sm.get(key), None);
sm.reattach(key, 100);
assert_eq!(sm.get(key), Some(&100));
```

```rust
fn reattach(self: & mut Self, detached_key: K, value: V)
```



## slotmap::dense::DenseSlotMap::values

*Function*

An iterator visiting all values in an arbitrary order. The iterator
element type is `&'a V`.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = DenseSlotMap::new();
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



## slotmap::dense::DenseSlotMap::values_as_slice

*Function*

Returns a slice containing all values in the slot map in an arbitrary
order (but in the same order as [`keys_as_slice`](Self::keys_as_slice)).

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = DenseSlotMap::new();
sm.insert(10);
sm.insert(20);
sm.insert(30);
let value_slice = sm.values_as_slice();
let values: HashSet<_> = value_slice.iter().collect();
let check: HashSet<_> = vec![&10, &20, &30].into_iter().collect();
assert_eq!(values, check);
// The keys correspond to the values.
assert_eq!(value_slice[0], sm[sm.keys_as_slice()[0]]);
```

```rust
fn values_as_slice(self: &Self) -> &[V]
```



## slotmap::dense::DenseSlotMap::values_mut

*Function*

An iterator visiting all values mutably in an arbitrary order. The
iterator element type is `&'a mut V`.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = DenseSlotMap::new();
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



