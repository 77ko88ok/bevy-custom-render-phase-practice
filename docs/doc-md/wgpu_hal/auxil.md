**wgpu_hal > auxil**

# Module: auxil

## Contents

**Modules**

- [`db`](#db)

**Functions**

- [`cap_limits_to_be_under_the_sum_limit`](#cap_limits_to_be_under_the_sum_limit) - Evenly allocates space to each limit,

**Constants**

- [`MAX_I32_BINDING_SIZE`](#max_i32_binding_size) - Maximum binding size for the shaders that only support `i32` indexing.

---

## wgpu_hal::auxil::MAX_I32_BINDING_SIZE

*Constant*: `u32`

Maximum binding size for the shaders that only support `i32` indexing.
Interestingly, the index itself can't reach that high, because the minimum
element size is 4 bytes, but the compiler toolchain still computes the
offset at some intermediate point, internally, as i32.



## wgpu_hal::auxil::cap_limits_to_be_under_the_sum_limit

*Function*

Evenly allocates space to each limit,
capping them only if strictly necessary.

```rust
fn cap_limits_to_be_under_the_sum_limit<const N>(limits: [& mut u32; N], sum_limit: u32)
```



## Module: db



