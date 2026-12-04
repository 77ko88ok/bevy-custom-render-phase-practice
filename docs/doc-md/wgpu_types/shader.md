**wgpu_types > shader**

# Module: shader

## Contents

**Structs**

- [`CreateShaderModuleDescriptorPassthrough`](#createshadermoduledescriptorpassthrough) - Descriptor for a shader module given by any of several sources.
- [`PassthroughShaderEntryPoint`](#passthroughshaderentrypoint) - Describes a single entry point in a passthrough shader descriptor.
- [`ShaderRuntimeChecks`](#shaderruntimechecks) - Describes how shader bound checks should be performed.

---

## wgpu_types::shader::CreateShaderModuleDescriptorPassthrough

*Struct*

Descriptor for a shader module given by any of several sources.
These shaders are passed through directly to the underlying api.
At least one shader type that may be used by the backend must be `Some` or a panic is raised.

Note that you shouldn't expect this to work with bindings except on SPIR-V, and even on SPIR-V
there will be some caveats.

**Generic Parameters:**
- 'a
- L

**Fields:**
- `label: L` - Debug label of the shader module. This will show up in graphics debuggers for easy identification.
- `entry_points: alloc::borrow::Cow<'a, [PassthroughShaderEntryPoint<'a>]>` - The list of entry points and their corresponding workgroup sizes.
- `spirv: Option<alloc::borrow::Cow<'a, [u32]>>` - Binary SPIR-V data, in 4-byte words.
- `dxil: Option<alloc::borrow::Cow<'a, [u8]>>` - Shader DXIL source.
- `hlsl: Option<alloc::borrow::Cow<'a, str>>` - Shader HLSL source.
- `metallib: Option<alloc::borrow::Cow<'a, [u8]>>` - Shader MetalLib source.
- `msl: Option<alloc::borrow::Cow<'a, str>>` - Shader MSL source.
- `glsl: Option<alloc::borrow::Cow<'a, str>>` - Shader GLSL source (currently unused).
- `wgsl: Option<alloc::borrow::Cow<'a, str>>` - Shader WGSL source.

**Methods:**

- `fn map_label<K, impl FnOnce(&L) -> K>(self: &Self, fun: impl Trait) -> CreateShaderModuleDescriptorPassthrough<'a, K>` - Takes a closure and maps the label of the shader module descriptor into another.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wgpu_types::shader::PassthroughShaderEntryPoint

*Struct*

Describes a single entry point in a passthrough shader descriptor.

**Generic Parameters:**
- 'a

**Fields:**
- `name: alloc::borrow::Cow<'a, str>` - The name of the entry point. Only used in validation and for GLSL or DXIL.
- `workgroup_size: (u32, u32, u32)` - Number of workgroups in each dimension x, y and z. Only used for metal with

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu_types::shader::ShaderRuntimeChecks

*Struct*

Describes how shader bound checks should be performed.

**Fields:**
- `bounds_checks: bool` - Enforce bounds checks in shaders, even if the underlying driver doesn't
- `force_loop_bounding: bool`
- `ray_query_initialization_tracking: bool` - If false, the caller **MUST** ensure that in all passed shaders every function operating
- `task_shader_dispatch_tracking: bool` - If false, task shaders will not validate that the mesh shader grid they dispatch is within legal limits.
- `mesh_shader_primitive_indices_clamp: bool` - If false, mesh shaders won't clamp the output primitives' vertex indices, which can lead to
- `int_div_checks: bool` - If false, integer division and modulo operations will use raw instructions

**Methods:**

- `fn checked() -> Self` - Creates a new configuration where the shader is fully checked.
- `fn unchecked() -> Self` - Creates a new configuration where none of the checks are performed.
- `fn all(all_checks: bool) -> Self` - Creates a new configuration where all checks are enabled or disabled. To safely

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



