**radium > marker**

# Module: marker

## Contents

**Traits**

- [`BitOps`](#bitops) - Types supporting maybe-atomic bitwise operations.
- [`NumericOps`](#numericops) - Types supporting maybe-atomic arithmetic operations.

---

## radium::marker::BitOps

*Trait*

Types supporting maybe-atomic bitwise operations.

Types implementing this trait support the [`fetch_and`], [`fetch_nand`],
[`fetch_or`], and [`fetch_xor`] maybe-atomic operations.

[`fetch_and`]: crate::Radium::fetch_and
[`fetch_nand`]: crate::Radium::fetch_nand
[`fetch_or`]: crate::Radium::fetch_or
[`fetch_xor`]: crate::Radium::fetch_xor

`bool` and all integer fundamental types implement this.

```rust
# use core::sync::atomic::*;
# use radium::Radium;
let num: AtomicUsize = AtomicUsize::new(0);
Radium::fetch_or(&num, 2, Ordering::Relaxed);
```

Pointers do not. This will cause a compiler error.

```rust,compile_fail
# use core::sync::atomic::*;
# use radium::Radium;
# use core::ptr;
let ptr: AtomicPtr<usize> = Default::default();
Radium::fetch_or(&ptr, ptr::null_mut(), Ordering::Relaxed);
```



## radium::marker::NumericOps

*Trait*

Types supporting maybe-atomic arithmetic operations.

Types implementing this trait support the [`fetch_add`] and
[`fetch_sub`] maybe-atomic operations.

[`fetch_add`]: crate::Radium::fetch_add
[`fetch_sub`]: crate::Radium::fetch_sub

The integer types, such as `usize` and `i32`, implement this trait.

```rust
# use core::sync::atomic::*;
# use radium::Radium;
let num: AtomicUsize = AtomicUsize::new(2);
Radium::fetch_add(&num, 2, Ordering::Relaxed);
```

`bool` and pointers do not. This will cause a compiler error.

```rust,compile_fail
# use core::sync::atomic::*;
# use radium::Radium;
let bit: AtomicBool = AtomicBool::new(false);
Radium::fetch_add(&bit, true, Ordering::Relaxed);
```



