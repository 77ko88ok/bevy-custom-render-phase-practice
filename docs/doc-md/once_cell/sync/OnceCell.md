**once_cell > sync > OnceCell**

# Module: sync::OnceCell

## Contents

**Functions**

- [`set`](#set) - Sets the contents of this cell to `value`.

---

## once_cell::sync::OnceCell::set

*Function*

Sets the contents of this cell to `value`.

Returns `Ok(())` if the cell was empty and `Err(value)` if it was
full.

# Example

```
use once_cell::sync::OnceCell;

static CELL: OnceCell<i32> = OnceCell::new();

fn main() {
    assert!(CELL.get().is_none());

    std::thread::spawn(|| {
        assert_eq!(CELL.set(92), Ok(()));
    }).join().unwrap();

    assert_eq!(CELL.set(62), Err(62));
    assert_eq!(CELL.get(), Some(&92));
}
```

```rust
fn set(self: &Self, value: T) -> Result<(), T>
```



