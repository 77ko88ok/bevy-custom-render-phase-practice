**gpu_allocator > d3d12 > Allocator**

# Module: d3d12::Allocator

## Contents

**Functions**

- [`free`](#free)
- [`free_resource`](#free_resource) - Free a resource and its memory.

---

## gpu_allocator::d3d12::Allocator::free

*Function*

```rust
fn free(self: & mut Self, allocation: Allocation) -> Result<()>
```



## gpu_allocator::d3d12::Allocator::free_resource

*Function*

Free a resource and its memory.

```rust
fn free_resource(self: & mut Self, resource: Resource) -> Result<()>
```



