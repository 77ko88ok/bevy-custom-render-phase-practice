**indexmap > set > mutable**

# Module: set::mutable

## Contents

**Traits**

- [`MutableValues`](#mutablevalues) - Opt-in mutable access to [`IndexSet`] values.

---

## indexmap::set::mutable::MutableValues

*Trait*

Opt-in mutable access to [`IndexSet`] values.

These methods expose `&mut T`, mutable references to the value as it is stored
in the set.
You are allowed to modify the values in the set **if the modification
does not change the value's hash and equality**.

If values are modified erroneously, you can no longer look them up.
This is sound (memory safe) but a logical error hazard (just like
implementing `PartialEq`, `Eq`, or `Hash` incorrectly would be).

`use` this trait to enable its methods for `IndexSet`.

This trait is sealed and cannot be implemented for types outside this crate.

**Methods:**

- `Value`
- `get_full_mut2`: Return item index and mutable reference to the value
- `get_index_mut2`: Return mutable reference to the value at an index.
- `retain2`: Scan through each value in the set and keep those where the



