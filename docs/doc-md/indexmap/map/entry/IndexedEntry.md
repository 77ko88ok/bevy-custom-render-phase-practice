**indexmap > map > entry > IndexedEntry**

# Module: map::entry::IndexedEntry

## Contents

**Functions**

- [`index`](#index) - Return the index of the key-value pair
- [`into_mut`](#into_mut) - Converts into a mutable reference to the entry's value in the map,

---

## indexmap::map::entry::IndexedEntry::index

*Function*

Return the index of the key-value pair

```rust
fn index(self: &Self) -> usize
```



## indexmap::map::entry::IndexedEntry::into_mut

*Function*

Converts into a mutable reference to the entry's value in the map,
with a lifetime bound to the map itself.

```rust
fn into_mut(self: Self) -> &'a  mut V
```



