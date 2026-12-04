**indexmap > inner > entry > VacantEntry**

# Module: inner::entry::VacantEntry

## Contents

**Functions**

- [`shift_insert`](#shift_insert) - Inserts the entry's key and the given value into the map at the given index,

---

## indexmap::inner::entry::VacantEntry::shift_insert

*Function*

Inserts the entry's key and the given value into the map at the given index,
shifting others to the right, and returns a mutable reference to the value.

***Panics*** if `index` is out of bounds.

Computes in **O(n)** time (average).

```rust
fn shift_insert(self: Self, index: usize, value: V) -> &'a  mut V
```



