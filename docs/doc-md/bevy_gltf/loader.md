**bevy_gltf > loader**

# Module: loader

## Contents

**Modules**

- [`extensions`](#extensions) - glTF extensions defined by the Khronos Group and other vendors
- [`gltf_ext`](#gltf_ext) - Methods to access information from [`gltf`] types

**Structs**

- [`GltfLoader`](#gltfloader) - Loads glTF files with all of their data as their corresponding bevy representations.
- [`GltfLoaderSettings`](#gltfloadersettings) - Specifies optional settings for processing gltfs at load time. By default, all recognized contents of
- [`MorphTargetNames`](#morphtargetnames) - Applications like Blender place shape key names in
- [`PrimitiveMorphAttributesIter`](#primitivemorphattributesiter) - An Iterator that iterates over morph target positions, normals,

**Enums**

- [`GltfError`](#gltferror) - An error that occurs when loading a glTF file.

**Constants**

- [`MAX_JOINTS`](#max_joints) - Must match [`MAX_JOINTS`](https://docs.rs/bevy/latest/bevy/pbr/constant.MAX_JOINTS.html)

---

## bevy_gltf::loader::GltfError

*Enum*

An error that occurs when loading a glTF file.

**Variants:**
- `UnsupportedPrimitive{ mode: gltf::Mode }` - Unsupported primitive mode.
- `Gltf(gltf::Error)` - Invalid glTF file.
- `MissingBlob` - Binary blob is missing.
- `Base64Decode(base64::DecodeError)` - Decoding the base64 mesh data failed.
- `BufferFormatUnsupported` - Unsupported buffer format.
- `InvalidBufferUri(String, bevy_asset::ParseAssetPathError)` - The buffer URI was unable to be resolved with respect to the asset path.
- `InvalidImageMimeType(String)` - Invalid image mime type.
- `ImageError(bevy_image::TextureError)` - Error when loading a texture. Might be due to a disabled image file format feature.
- `InvalidImageUri(String, bevy_asset::ParseAssetPathError)` - The image URI was unable to be resolved with respect to the asset path.
- `ReadAssetBytesError(bevy_asset::ReadAssetBytesError)` - Failed to read bytes from an asset path.
- `AssetLoadError(bevy_asset::AssetLoadError)` - Failed to load asset from an asset path.
- `MissingAnimationSampler(usize)` - Missing sampler for an animation.
- `GenerateTangentsError(bevy_mesh::GenerateTangentsError)` - Failed to generate tangents.
- `MorphTarget(bevy_mesh::morph::MorphBuildError)` - Failed to generate morph targets.
- `CircularChildren(String)` - Circular children in Nodes
- `Io(std::io::Error)` - Failed to load a file.

**Trait Implementations:**

- **From**
  - `fn from(source: bevy_mesh::GenerateTangentsError) -> Self`
- **From**
  - `fn from(source: base64::DecodeError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: AssetLoadError) -> Self`
- **From**
  - `fn from(source: gltf::Error) -> Self`
- **From**
  - `fn from(source: Error) -> Self`
- **From**
  - `fn from(source: ReadAssetBytesError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: bevy_mesh::morph::MorphBuildError) -> Self`
- **From**
  - `fn from(source: TextureError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## bevy_gltf::loader::GltfLoader

*Struct*

Loads glTF files with all of their data as their corresponding bevy representations.

**Fields:**
- `supported_compressed_formats: bevy_image::CompressedImageFormats` - List of compressed image formats handled by the loader.
- `custom_vertex_attributes: bevy_platform::collections::HashMap<Box<str>, bevy_mesh::MeshVertexAttribute>` - Custom vertex attributes that will be recognized when loading a glTF file.
- `default_sampler: alloc::sync::Arc<std::sync::Mutex<bevy_image::ImageSamplerDescriptor>>` - Arc to default [`ImageSamplerDescriptor`].
- `default_convert_coordinates: crate::convert_coordinates::GltfConvertCoordinates` - The default glTF coordinate conversion setting. This can be overridden
- `extensions: alloc::sync::Arc<async_lock::RwLock<Vec<Box<dyn extensions::ErasedGltfExtensionHandler>>>>` - glTF extension data processors.
- `default_skinned_mesh_bounds_policy: crate::GltfSkinnedMeshBoundsPolicy` - The default policy for skinned mesh bounds. Can be overridden by
- `default_mesh_compression: bevy_mesh::MeshCompressionArgs` - Default mesh compression arguments for the loaded meshes.

**Methods:**

- `fn load_gltf<'a, 'b, 'c>(loader: &GltfLoader, bytes: &'a [u8], load_context: &'b  mut LoadContext<'c>, settings: &'b GltfLoaderSettings) -> Result<Gltf, GltfError>` - Loads an entire glTF file.

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **AssetLoader**
  - `fn load(self: &Self, reader: & mut dyn Reader, settings: &GltfLoaderSettings, load_context: & mut LoadContext) -> Result<Gltf, <Self as >::Error>`
  - `fn extensions(self: &Self) -> &[&str]`



## bevy_gltf::loader::GltfLoaderSettings

*Struct*

Specifies optional settings for processing gltfs at load time. By default, all recognized contents of
the gltf will be loaded.

# Example

To load a gltf but exclude the cameras, replace a call to `asset_server.load("my.gltf")` with
```no_run
# use bevy_asset::{AssetServer, Handle};
# use bevy_gltf::*;
# let asset_server: AssetServer = panic!();
let gltf_handle: Handle<Gltf> = asset_server.load_builder().with_settings(
        |s: &mut GltfLoaderSettings| {
            s.load_cameras = false;
        }
    )
    .load("my.gltf");
```

**Fields:**
- `load_meshes: bevy_asset::RenderAssetUsages` - If empty, the gltf mesh nodes will be skipped.
- `load_materials: bevy_asset::RenderAssetUsages` - If empty, the gltf materials will be skipped.
- `load_cameras: bool` - If true, the loader will spawn cameras for gltf camera nodes.
- `load_lights: bool` - If true, the loader will spawn lights for gltf light nodes.
- `load_animations: bool` - If true, the loader will load `AnimationClip` assets, and also add
- `include_source: bool` - If true, the loader will include the root of the gltf root node.
- `default_sampler: Option<bevy_image::ImageSamplerDescriptor>` - Overrides the default sampler. Data from sampler node is added on top of that.
- `override_sampler: bool` - If true, the loader will ignore sampler data from gltf and use the default sampler.
- `validate: bool` - If false, the loader will load gltf json without validation, for unsupported extension it will ignore validation check.
- `convert_coordinates: Option<crate::convert_coordinates::GltfConvertCoordinates>` - Overrides the default glTF coordinate conversion setting.
- `skinned_mesh_bounds_policy: Option<crate::GltfSkinnedMeshBoundsPolicy>` - Optionally overrides [`GltfPlugin::skinned_mesh_bounds_policy`](crate::GltfPlugin).
- `mesh_compression: Option<bevy_mesh::MeshCompressionArgs>` - Mesh attribute compression arguments for the loaded meshes.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## bevy_gltf::loader::MAX_JOINTS

*Constant*: `usize`

Must match [`MAX_JOINTS`](https://docs.rs/bevy/latest/bevy/pbr/constant.MAX_JOINTS.html)



## bevy_gltf::loader::MorphTargetNames

*Struct*

Applications like Blender place shape key names in
the glTF extras as a list of target names.

**Fields:**
- `target_names: Vec<String>` - The list of target names (or shape keys)

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## bevy_gltf::loader::PrimitiveMorphAttributesIter

*Struct*

An Iterator that iterates over morph target positions, normals,
and tangents while optionally handling coordinate conversions.
Used when setting morph targets on a `Mesh` while reading them
from a primitive.

**Generic Parameters:**
- 's

**Fields:**
- `convert_coordinates: bool` - Should the values be converted
- `positions: Option<gltf::accessor::Iter<'s, [f32; 3]>>` - Vertex position displacements
- `normals: Option<gltf::accessor::Iter<'s, [f32; 3]>>` - Vertex normal displacements
- `tangents: Option<gltf::accessor::Iter<'s, [f32; 3]>>` - Vertex tangent displacements

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## Module: extensions

glTF extensions defined by the Khronos Group and other vendors



## Module: gltf_ext

Methods to access information from [`gltf`] types



