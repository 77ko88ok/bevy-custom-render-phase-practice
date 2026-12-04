**bevy_material**

# Module: bevy_material

## Contents

**Modules**

- [`bind_group_layout_entries`](#bind_group_layout_entries)
- [`descriptor`](#descriptor)
- [`key`](#key)
- [`labels`](#labels)
- [`prelude`](#prelude) - The material prelude.
- [`specialize`](#specialize)

**Structs**

- [`MaterialProperties`](#materialproperties) - Common material properties, calculated for a specific material instance.

---

## bevy_material::MaterialProperties

*Struct*

Common material properties, calculated for a specific material instance.

**Fields:**
- `render_method: OpaqueRendererMethod` - Is this material should be rendered by the deferred renderer when.
- `alpha_mode: AlphaMode` - The [`AlphaMode`] of this material.
- `mesh_pipeline_key_bits: crate::ErasedMeshPipelineKey` - The bits in the [`ErasedMeshPipelineKey`] for this material.
- `depth_bias: f32` - Add a bias to the view depth of the mesh which can be used to force a specific render order
- `reads_view_transmission_texture: bool` - Whether the material would like to read from
- `render_phase_type: RenderPhaseType`
- `material_layout: Option<crate::descriptor::BindGroupLayoutDescriptor>`
- `draw_functions: smallvec::SmallVec<[(crate::InternedDrawFunctionLabel, crate::DrawFunctionId); 11]>` - Backing array is a size of 11 because the [`StandardMaterial`](https://docs.rs/bevy/latest/bevy/pbr/struct.StandardMaterial.html)
- `shaders: smallvec::SmallVec<[(crate::InternedShaderLabel, bevy_asset::Handle<bevy_shader::Shader>); 6]>` - Backing array is a size of 6 because the [`StandardMaterial`](https://docs.rs/bevy/latest/bevy/pbr/struct.StandardMaterial.html)
- `bindless: bool` - Whether this material *actually* uses bindless resources, taking the
- `base_specialize: Option<crate::BaseSpecializeFn>`
- `prepass_specialize: Option<crate::PrepassSpecializeFn>`
- `user_specialize: Option<crate::UserSpecializeFn>`
- `material_key: crate::ErasedMaterialKey` - The key for this material, typically a bitfield of flags that are used to modify
- `shadows_enabled: bool` - Whether shadows are enabled for this material
- `prepass_enabled: bool` - Whether prepass is enabled for this material
- `oit_enabled: bool` - Whether OIT is enabled for this material

**Methods:**

- `fn get_shader<impl ShaderLabel>(self: &Self, label: impl Trait) -> Option<Handle<Shader>>`
- `fn add_shader<impl ShaderLabel>(self: & mut Self, label: impl Trait, shader: Handle<Shader>)`
- `fn get_draw_function<impl DrawFunctionLabel>(self: &Self, label: impl Trait) -> Option<DrawFunctionId>`
- `fn add_draw_function<impl DrawFunctionLabel>(self: & mut Self, label: impl Trait, draw_function: DrawFunctionId)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## Module: bind_group_layout_entries



## Module: descriptor



## Module: key



## Module: labels



## Module: prelude

The material prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: specialize



