**wgpu_types > texture > format > TextureFormat**

# Module: texture::format::TextureFormat

## Contents

**Functions**

- [`target_component_alignment`](#target_component_alignment) - See <https://gpuweb.github.io/gpuweb/#render-target-component-alignment>
- [`target_pixel_byte_cost`](#target_pixel_byte_cost) - The number of bytes occupied per pixel in a color attachment

---

## wgpu_types::texture::format::TextureFormat::target_component_alignment

*Function*

See <https://gpuweb.github.io/gpuweb/#render-target-component-alignment>

```rust
fn target_component_alignment(self: &Self) -> Option<u32>
```



## wgpu_types::texture::format::TextureFormat::target_pixel_byte_cost

*Function*

The number of bytes occupied per pixel in a color attachment
<https://gpuweb.github.io/gpuweb/#render-target-pixel-byte-cost>

```rust
fn target_pixel_byte_cost(self: &Self) -> Option<u32>
```



