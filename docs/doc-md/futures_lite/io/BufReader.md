**futures_lite > io > BufReader**

# Module: io::BufReader

## Contents

**Functions**

- [`into_inner`](#into_inner) - Unwraps the buffered reader, returning the underlying reader.

---

## futures_lite::io::BufReader::into_inner

*Function*

Unwraps the buffered reader, returning the underlying reader.

Note that any leftover data in the internal buffer will be lost.

# Examples

```
use futures_lite::io::BufReader;

let input: &[u8] = b"hello";
let reader = BufReader::new(input);

assert_eq!(reader.into_inner(), input);
```

```rust
fn into_inner(self: Self) -> R
```



