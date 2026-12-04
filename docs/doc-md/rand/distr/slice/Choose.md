**rand > distr > slice > Choose**

# Module: distr::slice::Choose

## Contents

**Functions**

- [`new`](#new) - Create a new `Choose` instance which samples uniformly from the slice.

---

## rand::distr::slice::Choose::new

*Function*

Create a new `Choose` instance which samples uniformly from the slice.

Returns error [`Empty`] if the slice is empty.

```rust
fn new(slice: &'a [T]) -> Result<Self, Empty>
```



