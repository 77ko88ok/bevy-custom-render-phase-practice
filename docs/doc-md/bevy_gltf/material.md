**bevy_gltf > material**

# Module: material

## Contents

**Structs**

- [`GltfMaterial`](#gltfmaterial) - Data to build a Gltf Material

---

## bevy_gltf::material::GltfMaterial

*Struct*

Data to build a Gltf Material

See [`StandardMaterial`](https://docs.rs/bevy/latest/bevy/pbr/struct.StandardMaterial.html) for details

**Fields:**
- `base_color: bevy_color::Color` - The color of the surface of the material before lighting.
- `base_color_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`GltfMaterial::base_color_texture`].
- `base_color_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - The texture component of the material's color before lighting.
- `emissive: bevy_color::LinearRgba` - Color the material "emits" to the camera.
- `emissive_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`GltfMaterial::emissive_texture`].
- `emissive_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - The emissive map, multiplies pixels with [`GltfMaterial::emissive`]
- `perceptual_roughness: f32` - Linear perceptual roughness.
- `metallic: f32` - How "metallic" the material appears, within `[0.0, 1.0]`.
- `metallic_roughness_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`GltfMaterial::metallic_roughness_texture`].
- `metallic_roughness_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - Metallic and roughness maps, stored as a single texture.
- `reflectance: f32` - Specular intensity for non-metals on a linear scale of `[0.0, 1.0]`.
- `specular_tint: bevy_color::Color` - A color with which to modulate the [`GltfMaterial::reflectance`] for
- `specular_transmission: f32` - The amount of light transmitted _specularly_ through the material (i.e. via refraction).
- `thickness: f32` - Thickness of the volume beneath the material surface.
- `ior: f32` - The [index of refraction](https://en.wikipedia.org/wiki/Refractive_index) of the material.
- `attenuation_distance: f32` - How far, on average, light travels through the volume beneath the material's
- `attenuation_color: bevy_color::Color` - The resulting (non-absorbed) color after white light travels through the attenuation distance.
- `normal_map_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`GltfMaterial::normal_map_texture`].
- `normal_map_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - Used to fake the lighting of bumps and dents on a material.
- `occlusion_channel: bevy_mesh::UvChannel` - The UV channel to use for the [`GltfMaterial::occlusion_texture`].
- `occlusion_texture: Option<bevy_asset::Handle<bevy_image::Image>>` - Specifies the level of exposure to ambient light.
- `clearcoat: f32` - An extra thin translucent layer on top of the main PBR layer. This is
- `clearcoat_perceptual_roughness: f32` - The roughness of the clearcoat material. This is specified in exactly
- `anisotropy_strength: f32` - Increases the roughness along a specific direction, so that the specular
- `anisotropy_rotation: f32` - The direction of increased roughness, in radians relative to the mesh
- `double_sided: bool` - Support two-sided lighting by automatically flipping the normals for "back" faces
- `cull_mode: Option<wgpu_types::Face>` - Support two-sided lighting by automatically flipping the normals for "back" faces
- `unlit: bool` - Whether to apply only the base color to this material.
- `alpha_mode: bevy_material::AlphaMode` - How to apply the alpha channel of the `base_color_texture`.
- `uv_transform: bevy_math::Affine2` - The transform applied to the UVs corresponding to `ATTRIBUTE_UV_0` on the mesh before sampling. Default is identity.

**Traits:** Asset

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



