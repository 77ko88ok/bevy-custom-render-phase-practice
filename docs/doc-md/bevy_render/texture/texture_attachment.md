**bevy_render > texture > texture_attachment**

# Module: texture::texture_attachment

## Contents

**Structs**

- [`ColorAttachment`](#colorattachment) - A wrapper for a [`CachedTexture`] that is used as a [`RenderPassColorAttachment`].
- [`DepthStencilAttachment`](#depthstencilattachment) - A wrapper for a [`CachedTexture`] that is used as a depth [`RenderPassDepthStencilAttachment`].
- [`DepthStencilViewAttachment`](#depthstencilviewattachment) - A wrapper for a [`TextureView`] that is used as a [`RenderPassDepthStencilAttachment`].
- [`OutputColorAttachment`](#outputcolorattachment) - A wrapper for a [`TextureView`] that is used as a [`RenderPassColorAttachment`] for a view

**Enums**

- [`DepthStencilViews`](#depthstencilviews) - Depth and stencil views of a depth texture.

---

## bevy_render::texture::texture_attachment::ColorAttachment

*Struct*

A wrapper for a [`CachedTexture`] that is used as a [`RenderPassColorAttachment`].

**Fields:**
- `texture: super::CachedTexture`
- `resolve_target: Option<super::CachedTexture>`
- `previous_frame_texture: Option<super::CachedTexture>`

**Methods:**

- `fn new(texture: CachedTexture, resolve_target: Option<CachedTexture>, previous_frame_texture: Option<CachedTexture>, clear_color: Option<WgpuColor>) -> Self`
- `fn get_attachment(self: &Self) -> RenderPassColorAttachment` - Get this texture view as an attachment. The attachment will be cleared with a value of
- `fn get_unsampled_attachment(self: &Self) -> RenderPassColorAttachment` - Get this texture view as an attachment, without the resolve target. The attachment will be cleared with

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::texture::texture_attachment::DepthStencilAttachment

*Struct*

A wrapper for a [`CachedTexture`] that is used as a depth [`RenderPassDepthStencilAttachment`].

**Fields:**
- `texture: super::CachedTexture`
- `previous_frame_texture: Option<super::CachedTexture>`
- `previous_frame_depth_stencil_views: Option<DepthStencilViews>`

**Methods:**

- `fn depth_stencil_views(self: &Self) -> &DepthStencilViews`
- `fn new(texture: CachedTexture, previous_frame_texture: Option<CachedTexture>, depth_clear_value: Option<f32>, stencil_clear_value: Option<u32>) -> Self`
- `fn get_attachment(self: &Self, store: StoreOp) -> RenderPassDepthStencilAttachment` - Get this texture view as an attachment. The attachment will be cleared with a value of
- `fn prepare_for_new_frame(self: &Self)` - Marks this depth attachment as unused this frame so that it'll be

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::texture::texture_attachment::DepthStencilViewAttachment

*Struct*

A wrapper for a [`TextureView`] that is used as a [`RenderPassDepthStencilAttachment`].

**Fields:**
- `depth_stencil_views: DepthStencilViews`

**Methods:**

- `fn new(depth_stencil_views: DepthStencilViews, depth_clear_value: Option<f32>, stencil_clear_value: Option<u32>) -> Self`
- `fn get_attachment(self: &Self, store: StoreOp) -> RenderPassDepthStencilAttachment` - Get this texture view as an attachment. The attachment will be cleared with a value of
- `fn prepare_for_new_frame(self: &Self)` - Marks this depth attachment as unused this frame so that it'll be

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::texture::texture_attachment::DepthStencilViews

*Enum*

Depth and stencil views of a depth texture.

Texture views with single depth or stencil aspect can be read in shaders.
Texture views with all aspect is renderable.
See <https://gpuweb.github.io/gpuweb/#depth-formats>
and <https://gpuweb.github.io/gpuweb/#abstract-opdef-renderable-texture-view>.

**Variants:**
- `DepthOnly{ depth_view: crate::render_resource::TextureView }` - The texture only has depth aspect.
- `StencilOnly{ stencil_view: crate::render_resource::TextureView }` - The texture only has stencil aspect.
- `DepthStencil{ combined_view: crate::render_resource::TextureView, depth_view: crate::render_resource::TextureView, stencil_view: crate::render_resource::TextureView }` - The texture has combined depth and stencil.

**Methods:**

- `fn depth_only_view(self: &Self) -> Option<&TextureView>` - Return [`DepthStencilViews::DepthStencil::depth_view`] or [`DepthStencilViews::DepthOnly::depth_view`] or `None`.
- `fn stencil_only_view(self: &Self) -> Option<&TextureView>` - Return [`DepthStencilViews::DepthStencil::stencil_view`] or [`DepthStencilViews::StencilOnly::stencil_view`] or `None`.
- `fn attachment_view(self: &Self) -> &TextureView` - Return [`DepthStencilViews::DepthStencil::combined_view`] or [`DepthStencilViews::DepthOnly::depth_view`] or [`DepthStencilViews::StencilOnly::stencil_view`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::texture::texture_attachment::OutputColorAttachment

*Struct*

A wrapper for a [`TextureView`] that is used as a [`RenderPassColorAttachment`] for a view
target's final output texture.

**Fields:**
- `view: crate::render_resource::TextureView`
- `view_format: crate::render_resource::TextureFormat`

**Methods:**

- `fn new(view: TextureView, view_format: TextureFormat) -> Self`
- `fn get_attachment(self: &Self, clear_color: Option<LinearRgba>) -> RenderPassColorAttachment` - Get this texture view as an attachment. The attachment will be cleared with a value of
- `fn needs_present(self: &Self) -> bool` - Returns `true` if this attachment has been written to by a render pass.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



