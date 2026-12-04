**bevy_render > texture > gpu_image**

# Module: texture::gpu_image

## Contents

**Structs**

- [`GpuImage`](#gpuimage) - The GPU-representation of an [`Image`].

---

## bevy_render::texture::gpu_image::GpuImage

*Struct*

The GPU-representation of an [`Image`].
Consists of the [`Texture`], its [`TextureView`] and the corresponding [`Sampler`], and the texture's size.

**Fields:**
- `texture: crate::Texture`
- `texture_view: crate::TextureView`
- `sampler: crate::Sampler`
- `texture_descriptor: wgpu_types::TextureDescriptor<Option<&'static str>, &'static [wgpu::TextureFormat]>`
- `texture_view_descriptor: Option<wgpu_types::TextureViewDescriptor<Option<&'static str>>>`
- `had_data: bool`

**Methods:**

- `fn aspect_ratio(self: &Self) -> AspectRatio` - Returns the aspect ratio (width / height) of a 2D image.
- `fn size_2d(self: &Self) -> UVec2` - Returns the size of a 2D image.
- `fn view_format(self: &Self) -> TextureFormat` - Gets the view format of this image.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **RenderAsset**
  - `fn asset_usage(image: &<Self as >::SourceAsset) -> RenderAssetUsages`
  - `fn take_gpu_data(source: & mut <Self as >::SourceAsset, previous_gpu_asset: Option<&Self>) -> Result<<Self as >::SourceAsset, AssetExtractionError>`
  - `fn byte_len(image: &<Self as >::SourceAsset) -> Option<usize>`
  - `fn prepare_asset(image: <Self as >::SourceAsset, _: AssetId<<Self as >::SourceAsset>, (render_device, render_queue, default_sampler): & mut SystemParamItem<<Self as >::Param>, previous_asset: Option<&Self>) -> Result<Self, PrepareAssetError<<Self as >::SourceAsset>>` - Converts the extracted image into a [`GpuImage`].
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



