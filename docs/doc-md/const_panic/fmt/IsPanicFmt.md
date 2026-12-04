**const_panic > fmt > IsPanicFmt**

# Module: fmt::IsPanicFmt

## Contents

**Functions**

- [`coerce`](#coerce) - For coercing `&T` to `StdWrapper<&T>`.

---

## const_panic::fmt::IsPanicFmt::coerce

*Function*

For coercing `&T` to `StdWrapper<&T>`.

```rust
fn coerce<'a>(self: Self, x: &'a T) -> CoerceReturnOutput<&'a T, K>
```



