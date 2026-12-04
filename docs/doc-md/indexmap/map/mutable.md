**indexmap > map > mutable**

# Module: map::mutable

## Contents

**Traits**

- [`MutableEntryKey`](#mutableentrykey) - Opt-in mutable access to [`Entry`] keys.
- [`MutableKeys`](#mutablekeys) - Opt-in mutable access to [`IndexMap`] keys.

---

## indexmap::map::mutable::MutableEntryKey

*Trait*

Opt-in mutable access to [`Entry`] keys.

These methods expose `&mut K`, mutable references to the key as it is stored
in the map.
You are allowed to modify the keys in the map **if the modification
does not change the key's hash and equality**.

If keys are modified erroneously, you can no longer look them up.
This is sound (memory safe) but a logical error hazard (just like
implementing `PartialEq`, `Eq`, or `Hash` incorrectly would be).

`use` this trait to enable its methods for `Entry`.

This trait is sealed and cannot be implemented for types outside this crate.

**Methods:**

- `Key`
- `key_mut`: Gets a mutable reference to the entry's key, either within the map if occupied,



## indexmap::map::mutable::MutableKeys

*Trait*

Opt-in mutable access to [`IndexMap`] keys.

These methods expose `&mut K`, mutable references to the key as it is stored
in the map.
You are allowed to modify the keys in the map **if the modification
does not change the key's hash and equality**.

If keys are modified erroneously, you can no longer look them up.
This is sound (memory safe) but a logical error hazard (just like
implementing `PartialEq`, `Eq`, or `Hash` incorrectly would be).

`use` this trait to enable its methods for `IndexMap`.

This trait is sealed and cannot be implemented for types outside this crate.

**Methods:**

- `Key`
- `Value`
- `get_full_mut2`: Return item index, mutable reference to key and value
- `get_index_mut2`: Return mutable reference to key and value at an index.
- `iter_mut2`: Return an iterator over the key-value pairs of the map, in their order
- `retain2`: Scan through each key-value pair in the map and keep those where the



