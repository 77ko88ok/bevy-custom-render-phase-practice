**hashbrown > map > VacantEntryRef**

# Module: map::VacantEntryRef

## Contents

**Functions**

- [`insert`](#insert) - Sets the value of the entry with the `VacantEntryRef`'s key,

---

## hashbrown::map::VacantEntryRef::insert

*Function*

Sets the value of the entry with the `VacantEntryRef`'s key,
and returns a mutable reference to it.

# Examples

```
use hashbrown::HashMap;
use hashbrown::hash_map::EntryRef;

let mut map: HashMap<String, u32> = HashMap::new();
let key: &str = "poneyland";

if let EntryRef::Vacant(o) = map.entry_ref(key) {
    o.insert(37);
}
assert_eq!(map["poneyland"], 37);
```

```rust
fn insert(self: Self, value: V) -> &'map  mut V
```



