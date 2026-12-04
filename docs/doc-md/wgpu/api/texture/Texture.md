**wgpu > api > texture > Texture**

# Module: api::texture::Texture

## Contents

**Functions**

- [`create_view`](#create_view) - Creates a view of this texture, specifying an interpretation of its texels and

---

## wgpu::api::texture::Texture::create_view

*Function*

Creates a view of this texture, specifying an interpretation of its texels and
possibly a subset of its layers and mip levels.

Texture views are needed to use a texture as a binding in a [`BindGroup`]
or as an attachment in a [`RenderPass`].

```rust
fn create_view(self: &Self, desc: &TextureViewDescriptor) -> TextureView
```



