**slotmap > hop > HopSlotMap**

# Module: hop::HopSlotMap

## Contents

**Functions**

- [`drain`](#drain) - Clears the slot map, returning all key-value pairs in an arbitrary order
- [`iter`](#iter) - An iterator visiting all key-value pairs in an arbitrary order. The
- [`iter_mut`](#iter_mut) - An iterator visiting all key-value pairs in an arbitrary order, with
- [`keys`](#keys) - An iterator visiting all keys in an arbitrary order. The iterator
- [`values`](#values) - An iterator visiting all values in an arbitrary order. The iterator
- [`values_mut`](#values_mut) - An iterator visiting all values mutably in an arbitrary order. The

---

## slotmap::hop::HopSlotMap::drain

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
let mut sm = HopSlotMap::new();
let k = sm.insert(0);
let v: Vec<_> = sm.drain().collect();
assert_eq!(sm.len(), 0);
assert_eq!(v, vec![(k, 0)]);
```

```rust
fn drain(self: & mut Self) -> Drain<K, V>
```



## slotmap::hop::HopSlotMap::iter

*Function*

An iterator visiting all key-value pairs in an arbitrary order. The
iterator element type is `(K, &'a V)`.

# Examples

```
# use slotmap::*;
let mut sm = HopSlotMap::new();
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



## slotmap::hop::HopSlotMap::iter_mut

*Function*

An iterator visiting all key-value pairs in an arbitrary order, with
mutable references to the values. The iterator element type is
`(K, &'a mut V)`.

# Examples

```
# use slotmap::*;
let mut sm = HopSlotMap::new();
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



## slotmap::hop::HopSlotMap::keys

*Function*

An iterator visiting all keys in an arbitrary order. The iterator
element type is `K`.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = HopSlotMap::new();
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



## slotmap::hop::HopSlotMap::values

*Function*

An iterator visiting all values in an arbitrary order. The iterator
element type is `&'a V`.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = HopSlotMap::new();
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



## slotmap::hop::HopSlotMap::values_mut

*Function*

An iterator visiting all values mutably in an arbitrary order. The
iterator element type is `&'a mut V`.

# Examples

```
# use slotmap::*;
# use std::collections::HashSet;
let mut sm = HopSlotMap::new();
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



