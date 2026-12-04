**gltf > material**

# Module: material

## Contents

**Structs**

- [`Material`](#material) - The material appearance of a primitive.
- [`NormalTexture`](#normaltexture) - Defines the normal texture of a material.
- [`OcclusionTexture`](#occlusiontexture) - Defines the occlusion texture of a material.
- [`PbrMetallicRoughness`](#pbrmetallicroughness) - A set of parameter values that are used to define the metallic-roughness
- [`Specular`](#specular) - Parameter values that define the strength and colour of the specular reflection of the material
- [`Transmission`](#transmission) - A set of parameter values that are used to define the transmissions
- [`Volume`](#volume) - Parameter values that define a volume for the transmission of light through the material

---

## gltf::material::Material

*Struct*

The material appearance of a primitive.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> Option<usize>` - Returns the internal JSON index if this `Material` was explicity defined.
- `fn alpha_cutoff(self: &Self) -> Option<f32>` - The optional alpha cutoff value of the material.
- `fn alpha_mode(self: &Self) -> AlphaMode` - The alpha rendering mode of the material.  The material's alpha rendering
- `fn double_sided(self: &Self) -> bool` - Specifies whether the material is double-sided.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn pbr_metallic_roughness(self: &Self) -> PbrMetallicRoughness<'a>` - Parameter values that define the metallic-roughness material model from
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, key: &str) -> Option<&Value>` - Get the value of an extension based on the name of the extension
- `fn transmission(self: &Self) -> Option<Transmission<'a>>` - Parameter values that define the transmission of light through the material
- `fn ior(self: &Self) -> Option<f32>` - Parameter values that define the index of refraction of the material
- `fn emissive_strength(self: &Self) -> Option<f32>` - Parameter value that adjusts the strength of emissive material properties
- `fn volume(self: &Self) -> Option<Volume<'a>>` - Parameter values that define a volume for the transmission of light through the material
- `fn specular(self: &Self) -> Option<Specular<'a>>` - Parameter values that define the strength and colour of the specular reflection of the material
- `fn normal_texture(self: &Self) -> Option<NormalTexture<'a>>` - A tangent space normal map.
- `fn occlusion_texture(self: &Self) -> Option<OcclusionTexture<'a>>` - The occlusion map texture.
- `fn emissive_texture(self: &Self) -> Option<texture::Info<'a>>` - The emissive map texture.
- `fn emissive_factor(self: &Self) -> [f32; 3]` - The emissive color of the material.
- `fn unlit(self: &Self) -> bool` - Specifies whether the material is unlit.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::material::NormalTexture

*Struct*

Defines the normal texture of a material.

**Generic Parameters:**
- 'a

**Methods:**

- `fn scale(self: &Self) -> f32` - Returns the scalar multiplier applied to each normal vector of the texture.
- `fn tex_coord(self: &Self) -> u32` - The set index of the texture's `TEXCOORD` attribute.
- `fn texture(self: &Self) -> texture::Texture<'a>` - Returns the referenced texture.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, key: &str) -> Option<&Value>` - Get the value of an extension based on the name of the extension
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &texture::Texture<'a>`



## gltf::material::OcclusionTexture

*Struct*

Defines the occlusion texture of a material.

**Generic Parameters:**
- 'a

**Methods:**

- `fn strength(self: &Self) -> f32` - Returns the scalar multiplier controlling the amount of occlusion applied.
- `fn tex_coord(self: &Self) -> u32` - Returns the set index of the texture's `TEXCOORD` attribute.
- `fn texture(self: &Self) -> texture::Texture<'a>` - Returns the referenced texture.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, key: &str) -> Option<&Value>` - Get the value of an extension based on the name of the extension
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &texture::Texture<'a>`



## gltf::material::PbrMetallicRoughness

*Struct*

A set of parameter values that are used to define the metallic-roughness
material model from Physically-Based Rendering (PBR) methodology.

**Generic Parameters:**
- 'a

**Methods:**

- `fn base_color_factor(self: &Self) -> [f32; 4]` - Returns the material's base color factor.
- `fn base_color_texture(self: &Self) -> Option<texture::Info<'a>>` - Returns the base color texture. The texture contains RGB(A) components
- `fn metallic_factor(self: &Self) -> f32` - Returns the metalness factor of the material.
- `fn roughness_factor(self: &Self) -> f32` - Returns the roughness factor of the material.
- `fn metallic_roughness_texture(self: &Self) -> Option<texture::Info<'a>>` - The metallic-roughness texture.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, key: &str) -> Option<&Value>` - Get the value of an extension based on the name of the extension
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.



## gltf::material::Specular

*Struct*

Parameter values that define the strength and colour of the specular reflection of the material

**Generic Parameters:**
- 'a

**Methods:**

- `fn specular_factor(self: &Self) -> f32` - The strength of the specular reflection.
- `fn specular_texture(self: &Self) -> Option<texture::Info<'a>>` - A texture that defines the strength of the specular reflection,
- `fn specular_color_factor(self: &Self) -> [f32; 3]` - The F0 color of the specular reflection (linear RGB).
- `fn specular_color_texture(self: &Self) -> Option<texture::Info<'a>>` - A texture that defines the F0 color of the specular reflection,
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.



## gltf::material::Transmission

*Struct*

A set of parameter values that are used to define the transmissions
factor of the material

**Generic Parameters:**
- 'a

**Methods:**

- `fn transmission_factor(self: &Self) -> f32` - Returns the material's transmission factor.
- `fn transmission_texture(self: &Self) -> Option<texture::Info<'a>>` - Returns the transmission texture.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.



## gltf::material::Volume

*Struct*

Parameter values that define a volume for the transmission of light through the material

**Generic Parameters:**
- 'a

**Methods:**

- `fn thickness_factor(self: &Self) -> f32` - The thickness of the volume beneath the surface. The value is
- `fn thickness_texture(self: &Self) -> Option<texture::Info<'a>>` - A texture that defines the thickness, stored in the G channel.
- `fn attenuation_distance(self: &Self) -> f32` - Density of the medium given as the average distance that light
- `fn attenuation_color(self: &Self) -> [f32; 3]` - The color that white light turns into due to absorption when
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.



