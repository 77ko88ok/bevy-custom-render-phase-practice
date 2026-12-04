**zerovec > map2d > cursor > ZeroMap2dCursor**

# Module: map2d::cursor::ZeroMap2dCursor

## Contents

**Functions**

- [`iter1_copied`](#iter1_copied) - Borrow an ordered iterator over keys1 and values for a particular key0.

---

## zerovec::map2d::cursor::ZeroMap2dCursor::iter1_copied

*Function*

Borrow an ordered iterator over keys1 and values for a particular key0.

The values are returned as copy types.

# Examples

```
use zerovec::ZeroMap2d;

let zm2d: ZeroMap2d<str, u8, u16> =
    [("a", 0u8, 1u16), ("b", 1u8, 1000u16), ("b", 2u8, 2000u16)]
        .into_iter()
        .collect();

let mut total_value = 0;

for cursor in zm2d.iter0() {
    for (_, value) in cursor.iter1_copied() {
        total_value += value;
    }
}

assert_eq!(total_value, 3001);
```

```rust
fn iter1_copied(self: &Self) -> impl Trait
```



