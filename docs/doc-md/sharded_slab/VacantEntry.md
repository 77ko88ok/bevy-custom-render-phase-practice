**sharded_slab > VacantEntry**

# Module: VacantEntry

## Contents

**Functions**

- [`key`](#key) - Return the integer index at which this entry will be inserted.

---

## sharded_slab::VacantEntry::key

*Function*

Return the integer index at which this entry will be inserted.

A value stored in this entry will be associated with this key.

# Examples

```
# use sharded_slab::*;
let mut slab = Slab::new();

let hello = {
    let entry = slab.vacant_entry().unwrap();
    let key = entry.key();

    entry.insert((key, "hello"));
    key
};

assert_eq!(hello, slab.get(hello).unwrap().0);
assert_eq!("hello", slab.get(hello).unwrap().1);
```

```rust
fn key(self: &Self) -> usize
```



