**wgpu_hal > dx12 > Device**

# Module: dx12::Device

## Contents

**Functions**

- [`texture_from_raw`](#texture_from_raw)

---

## wgpu_hal::dx12::Device::texture_from_raw

*Function*

```rust
fn texture_from_raw(resource: Direct3D12::ID3D12Resource, format: wgt::TextureFormat, dimension: wgt::TextureDimension, size: wgt::Extent3d, mip_level_count: u32, sample_count: u32) -> super::Texture
```



