**arrayvec > arrayvec > ArrayVec**

# Module: arrayvec::ArrayVec

## Contents

**Functions**

- [`set_len`](#set_len) - Set the vector’s length without dropping or moving out elements

---

## arrayvec::arrayvec::ArrayVec::set_len

*Function*

Set the vector’s length without dropping or moving out elements

This method is `unsafe` because it changes the notion of the
number of “valid” elements in the vector. Use with care.

This method uses *debug assertions* to check that `length` is
not greater than the capacity.

```rust
fn set_len(self: & mut Self, length: usize)
```



