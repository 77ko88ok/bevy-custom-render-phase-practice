**wgpu > util > texture_blitter > TextureBlitter**

# Module: util::texture_blitter::TextureBlitter

## Contents

**Functions**

- [`new`](#new) - Returns a [`TextureBlitter`] with default settings.

---

## wgpu::util::texture_blitter::TextureBlitter::new

*Function*

Returns a [`TextureBlitter`] with default settings.

# Arguments
- `device` - A [`Device`]
- `format` - The [`TextureFormat`] of the texture that will be copied to. This has to have the `RENDER_TARGET` usage.

Properties of the blitting (such as the [`BlendState`]) can be customised by using [`TextureBlitterBuilder`] instead.

```rust
fn new(device: &Device, format: TextureFormat) -> Self
```



