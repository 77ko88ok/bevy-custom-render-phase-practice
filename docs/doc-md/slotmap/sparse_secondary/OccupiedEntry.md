**slotmap > sparse_secondary > OccupiedEntry**

# Module: sparse_secondary::OccupiedEntry

## Contents

**Functions**

- [`get_mut`](#get_mut) - Gets a mutable reference to the value in the entry.
- [`into_mut`](#into_mut) - Converts the [`OccupiedEntry`] into a mutable reference to the value in

---

## slotmap::sparse_secondary::OccupiedEntry::get_mut

*Function*

Gets a mutable reference to the value in the entry.

If you need a reference to the [`OccupiedEntry`] which may outlive the
destruction of the [`Entry`] value, see [`into_mut`].

# Examples

```
# use slotmap::*;
# use slotmap::sparse_secondary::Entry;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();

let k = sm.insert(1);
sec.insert(k, 10);
if let Entry::Occupied(mut o) = sec.entry(k).unwrap() {
    *o.get_mut() = 20;
}
assert_eq!(sec[k], 20);
```

[`into_mut`]: Self::into_mut

```rust
fn get_mut(self: & mut Self) -> & mut V
```



## slotmap::sparse_secondary::OccupiedEntry::into_mut

*Function*

Converts the [`OccupiedEntry`] into a mutable reference to the value in
the entry with a lifetime bound to the map itself.

If you need multiple references to the [`OccupiedEntry`], see
[`get_mut`].

# Examples

```
# use slotmap::*;
# use slotmap::sparse_secondary::Entry;
let mut sm = SlotMap::new();
let mut sec = SparseSecondaryMap::new();

let k = sm.insert(0);
sec.insert(k, 0);

let r;
if let Entry::Occupied(o) = sec.entry(k).unwrap() {
    r = o.into_mut(); // v outlives the entry.
} else {
    r = sm.get_mut(k).unwrap();
}
*r = 1;
assert_eq!((sm[k], sec[k]), (0, 1));
```

[`get_mut`]: Self::get_mut

```rust
fn into_mut(self: Self) -> &'a  mut V
```



