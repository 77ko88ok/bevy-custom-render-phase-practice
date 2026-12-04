**once_cell > unsync > OnceCell**

# Module: unsync::OnceCell

## Contents

**Functions**

- [`set`](#set) - Sets the contents of this cell to `value`.

---

## once_cell::unsync::OnceCell::set

*Function*

Sets the contents of this cell to `value`.

Returns `Ok(())` if the cell was empty and `Err(value)` if it was
full.

# Example
```
use once_cell::unsync::OnceCell;

let cell = OnceCell::new();
assert!(cell.get().is_none());

assert_eq!(cell.set(92), Ok(()));
assert_eq!(cell.set(62), Err(62));

assert!(cell.get().is_some());
```

```rust
fn set(self: &Self, value: T) -> Result<(), T>
```



