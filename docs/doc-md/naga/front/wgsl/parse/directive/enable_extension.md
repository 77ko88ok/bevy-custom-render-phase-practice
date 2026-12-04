**naga > front > wgsl > parse > directive > enable_extension**

# Module: front::wgsl::parse::directive::enable_extension

## Contents

**Enums**

- [`EnableExtension`](#enableextension) - An enable-extension not guaranteed to be present in all environments.
- [`ImplementedEnableExtension`](#implementedenableextension) - A variant of [`EnableExtension::Implemented`].
- [`UnimplementedEnableExtension`](#unimplementedenableextension) - A variant of [`EnableExtension::Unimplemented`].

---

## naga::front::wgsl::parse::directive::enable_extension::EnableExtension

*Enum*

An enable-extension not guaranteed to be present in all environments.

WGSL spec.: <https://www.w3.org/TR/WGSL/#enable-extensions-sec>

**Variants:**
- `Implemented(ImplementedEnableExtension)`
- `Unimplemented(UnimplementedEnableExtension)`

**Methods:**

- `fn to_ident(self: Self) -> &'static str` - Maps this [`EnableExtension`] into the sentinel word associated with it in WGSL.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: ImplementedEnableExtension) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga::front::wgsl::parse::directive::enable_extension::ImplementedEnableExtension

*Enum*

A variant of [`EnableExtension::Implemented`].

**Variants:**
- `F16` - Enables `f16`/`half` primitive support in all shader languages.
- `DualSourceBlending` - Enables the `blend_src` attribute in WGSL.
- `ClipDistances` - Enables the `clip_distances` variable in WGSL.
- `WgpuMeshShader` - Enables the `wgpu_mesh_shader` extension, native only
- `WgpuRayQuery` - Enables the `wgpu_ray_query` extension, native only.
- `WgpuRayQueryVertexReturn` - Enables the `wgpu_ray_query_vertex_return` extension, native only.
- `WgpuRayTracingPipeline` - Enables the `wgpu_ray_tracing_pipeline` extension, native only.
- `WgpuCooperativeMatrix` - Enables the `wgpu_cooperative_matrix` extension, native only.
- `DrawIndex` - Enables the `draw_index` builtin. Not currently part of the WGSL spec but probably will be at some point.
- `PrimitiveIndex` - Enables the `@builtin(primitive_index)` attribute in WGSL.
- `WgpuPerVertex` - Enables the `wgpu_per_vertex` extension, allows using `@interpolate(per_vertex)` attribute in WGSL, native only.
- `WgpuBindingArray` - Enables the `wgpu_binding_array` extension, native only.
- `WgpuInt16` - Enables `i16`/`u16` 16-bit integer support in WGSL, native only.

**Methods:**

- `fn all() -> &'static [Self]` - Returns slice of all variants of [`ImplementedEnableExtension`].
- `fn capability(self: Self) -> crate::valid::Capabilities` - Returns the capability required for this enable extension.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga::front::wgsl::parse::directive::enable_extension::UnimplementedEnableExtension

*Enum*

A variant of [`EnableExtension::Unimplemented`].

**Variants:**
- `Subgroups` - Enables subgroup built-ins in all languages.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



