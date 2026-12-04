**zerocopy > error > ConvertError**

# Module: error::ConvertError

## Contents

**Functions**

- [`map_src`](#map_src) - Maps the source value associated with the conversion error.

---

## zerocopy::error::ConvertError::map_src

*Function*

Maps the source value associated with the conversion error.

This can help mitigate [issues with `Send`, `Sync` and `'static`
bounds][self#send-sync-and-static].

# Examples

```
use zerocopy::*;

let source: [u8; 3] = [0, 1, 2];

// Try to read a `u32` from `source`. This will fail because there are insufficient
// bytes in `source`.
let maybe_u32: Result<&u32, CastError<&[u8], u32>> = u32::ref_from_bytes(&source[..]);

// Map the error's source to its size and address.
let maybe_u32: Result<&u32, CastError<(usize, usize), u32>> = maybe_u32.map_err(|err| {
    err.map_src(|src| (src.len(), src.as_ptr() as usize))
});
```

```rust
fn map_src<NewSrc, impl FnOnce(Src) -> NewSrc>(self: Self, f: impl Trait) -> CastError<NewSrc, Dst>
```



