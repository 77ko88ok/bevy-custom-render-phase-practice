**read_fonts > collections > int_set > IntSet**

# Module: collections::int_set::IntSet

## Contents

**Functions**

- [`all`](#all) - Create a new set which contains all integers (exclusive).
- [`extend_unsorted`](#extend_unsorted) - An alternate version of [`extend()`] which is optimized for inserting an unsorted iterator of values.

---

## read_fonts::collections::int_set::IntSet::all

*Function*

Create a new set which contains all integers (exclusive).

```rust
fn all() -> Self
```



## read_fonts::collections::int_set::IntSet::extend_unsorted

*Function*

An alternate version of [`extend()`] which is optimized for inserting an unsorted iterator of values.

[`extend()`]: Self::extend

```rust
fn extend_unsorted<U>(self: & mut Self, iter: U)
```



