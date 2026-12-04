**futures_lite > io > Cursor**

# Module: io::Cursor

## Contents

**Functions**

- [`set_position`](#set_position) - Sets the position of this cursor.

---

## futures_lite::io::Cursor::set_position

*Function*

Sets the position of this cursor.

# Examples

```
use futures_lite::io::Cursor;

let mut cursor = Cursor::new(b"hello");
assert_eq!(cursor.position(), 0);

cursor.set_position(2);
assert_eq!(cursor.position(), 2);
```

```rust
fn set_position(self: & mut Self, pos: u64)
```



