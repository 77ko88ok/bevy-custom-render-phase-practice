**bevy_shader > shader_cache**

# Module: shader_cache

## Contents

**Structs**

- [`ShaderCache`](#shadercache) - A cache for shaders and shader imports, with asset state-tracking for
- [`ShaderResolver`](#shaderresolver) - A Wesl import resolver. Maps module paths to actual Wesl shader source.

**Enums**

- [`ShaderCacheError`](#shadercacheerror) - Type of error returned by a `PipelineCache` when the creation of a GPU pipeline object failed.
- [`ShaderCacheSource`](#shadercachesource) - Fully composed source code of a shader module, with all shader defs applied.
- [`ShaderDefVal`](#shaderdefval) - A compile time shader value definition to be inlined into the shader source.

**Type Aliases**

- [`CachedPipelineId`](#cachedpipelineid) - An id of a pipeline, typically in the [`PipelineCache`](https://docs.rs/bevy/latest/bevy/render/render_resource/struct.PipelineCache.html)

---

## bevy_shader::shader_cache::CachedPipelineId

*Type Alias*: `usize`

An id of a pipeline, typically in the [`PipelineCache`](https://docs.rs/bevy/latest/bevy/render/render_resource/struct.PipelineCache.html)
Typically corresponds to a unique combination of [`Shader`] and [`ShaderDefVal`]s.



## bevy_shader::shader_cache::ShaderCache

*Struct*

A cache for shaders and shader imports, with asset state-tracking for
waiting to load shaders until all imports are resolved.

Note that the `RenderDevice` generic parameter is a means by which
to avoid a cyclic dependency with `bevy_render`, while also permitting
alternative rendering implementations. The actual processing of the
shader source into a usable compiled module is left to the renderer.

**Generic Parameters:**
- ShaderModule
- RenderDevice

**Methods:**

- `fn new(device: RenderDevice, load_module: fn(...)) -> Self` - Creates a new [`ShaderCache`] with the given shader module loading
- `fn get(self: & mut Self, pipeline: CachedPipelineId, id: AssetId<Shader>, shader_defs: &[ShaderDefVal]) -> Result<Arc<ShaderModule>, ShaderCacheError>` - Attempts to retrieve or create a compiled shader module for the given
- `fn set_shader(self: & mut Self, id: AssetId<Shader>, shader: Shader) -> Vec<CachedPipelineId>` - Inserts and possibly replaces a shader at the given asset id.
- `fn remove(self: & mut Self, id: AssetId<Shader>) -> Vec<CachedPipelineId>` - Removes the shader with the given asset id.



## bevy_shader::shader_cache::ShaderCacheError

*Enum*

Type of error returned by a `PipelineCache` when the creation of a GPU pipeline object failed.

**Variants:**
- `ShaderNotLoaded(bevy_asset::AssetId<Shader>)`
- `ProcessShaderError(String)`
- `ShaderImportNotYetAvailable`
- `CreateShaderModule(String)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_shader::shader_cache::ShaderCacheSource

*Enum*

Fully composed source code of a shader module, with all shader defs applied.

This is roughly equivalent to [`wgpu::ShaderSource`](https://docs.rs/wgpu/latest/wgpu/enum.ShaderSource.html),
but with less variants and more concrete types instead of [`Cow`].

This source will be parsed and validated by the renderer.

Any necessary shader translation (e.g. from WGSL to SPIR-V or vice versa)
must be done internally by the renderer.

**Generic Parameters:**
- 'a

**Variants:**
- `SpirV(&'a [u8])` - SPIR-V module represented as a slice of words.
- `Wgsl(String)` - WGSL module as a string slice.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_shader::shader_cache::ShaderDefVal

*Enum*

A compile time shader value definition to be inlined into the shader source.
Variant tuples contain the name of the definition, and the value.

**Variants:**
- `Bool(alloc::borrow::Cow<'static, str>, bool)`
- `Int(alloc::borrow::Cow<'static, str>, i32)`
- `UInt(alloc::borrow::Cow<'static, str>, u32)`

**Methods:**

- `fn value_as_string(self: &Self) -> String` - Returns the value of the define as a string.

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(key: String) -> Self`
- **From**
  - `fn from(key: &'static str) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_shader::shader_cache::ShaderResolver

*Struct*

A Wesl import resolver. Maps module paths to actual Wesl shader source.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(module_path_to_asset_id: &'a HashMap<wesl::syntax::ModulePath, AssetId<Shader>>, shaders: &'a HashMap<AssetId<Shader>, Shader>, constants_source: &'a str) -> Self` - Creates a shader resolver with the given map of module paths to shader asset ids,

**Trait Implementations:**

- **Resolver**
  - `fn resolve_source(self: &Self, module_path: &wesl::syntax::ModulePath) -> Result<Cow<str>, wesl::error::ResolveError>`
  - `fn canonical_path(self: &Self, module_path: &wesl::syntax::ModulePath) -> wesl::syntax::ModulePath`
  - `fn display_name(self: &Self, module_path: &wesl::syntax::ModulePath) -> Option<String>`



