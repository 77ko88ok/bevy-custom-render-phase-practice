**bevy_render > batching > gpu_preprocessing > PreviousInstanceInputUniformBuffer**

# Module: batching::gpu_preprocessing::PreviousInstanceInputUniformBuffer

## Contents

**Functions**

- [`push`](#push) - Appends a value and returns its index. Thread-safe.
- [`reserve`](#reserve) - Pre-allocates capacity for concurrent [`Self::push`] calls.

---

## bevy_render::batching::gpu_preprocessing::PreviousInstanceInputUniformBuffer::push

*Function*

Appends a value and returns its index. Thread-safe.

[`Self::reserve`] must have been called first with sufficient capacity.

```rust
fn push(self: &Self, value: BPDI) -> u32
```



## bevy_render::batching::gpu_preprocessing::PreviousInstanceInputUniformBuffer::reserve

*Function*

Pre-allocates capacity for concurrent [`Self::push`] calls.

```rust
fn reserve(self: & mut Self, capacity: u32)
```



