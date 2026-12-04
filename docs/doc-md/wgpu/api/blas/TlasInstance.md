**wgpu > api > blas > TlasInstance**

# Module: api::blas::TlasInstance

## Contents

**Functions**

- [`new`](#new) - Construct TlasInstance.
- [`set_blas`](#set_blas) - Set the bottom level acceleration structure.

---

## wgpu::api::blas::TlasInstance::new

*Function*

Construct TlasInstance.
- blas: Reference to the bottom level acceleration structure
- transform: Transform buffer offset in bytes (optional, required if transform buffer is present)
- custom_data: Custom index for the instance used inside the shader (max 24 bits)
- mask: Mask for the instance used inside the shader to filter instances

Note: while one of these contains a reference to a BLAS that BLAS will not be dropped,
but it can still be destroyed. Destroying a BLAS that is referenced by one or more
TlasInstance(s) will immediately make them invalid. If one or more of those invalid
TlasInstances is inside a TlasPackage that is attempted to be built, the build will
generate a validation error.

```rust
fn new(blas: &Blas, transform: [f32; 12], custom_data: u32, mask: u8) -> Self
```



## wgpu::api::blas::TlasInstance::set_blas

*Function*

Set the bottom level acceleration structure.

See the note on [TlasInstance] about the
guarantees of keeping a BLAS alive.

```rust
fn set_blas(self: & mut Self, blas: &Blas)
```



