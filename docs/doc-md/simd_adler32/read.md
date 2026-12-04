**simd_adler32 > read**

# Module: read

## Contents

**Functions**

- [`adler32`](#adler32) - Compute Adler-32 hash on reader until EOF.

---

## simd_adler32::read::adler32

*Function*

Compute Adler-32 hash on reader until EOF.

# Example
```rust
use std::io::Cursor;
use simd_adler32::read::adler32;

let mut reader = Cursor::new(b"Hello there");
let hash = adler32(&mut reader).unwrap();

println!("{}", hash) // 800813569
```

```rust
fn adler32<R>(reader: & mut R) -> std::io::Result<u32>
```



