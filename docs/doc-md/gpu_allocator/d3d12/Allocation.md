**gpu_allocator > d3d12 > Allocation**

# Module: d3d12::Allocation

## Contents

**Functions**

- [`offset`](#offset) - Returns the offset of the allocation on the [`ID3D12Heap`].

---

## gpu_allocator::d3d12::Allocation::offset

*Function*

Returns the offset of the allocation on the [`ID3D12Heap`].
When creating a placed resource, this offset needs to be supplied as well.

```rust
fn offset(self: &Self) -> u64
```



