**indexmap > set > slice > Slice**

# Module: set::slice::Slice

## Contents

**Functions**

- [`split_at_checked`](#split_at_checked) - Divides one slice into two at an index.

---

## indexmap::set::slice::Slice::split_at_checked

*Function*

Divides one slice into two at an index.

Returns `None` if `index > len`.

```rust
fn split_at_checked(self: &Self, index: usize) -> Option<(&Self, &Self)>
```



