**bevy_shader > shader**

# Module: shader

## Contents

**Structs**

- [`Shader`](#shader) - An "unprocessed" shader. It can contain imports and conditional
- [`ShaderId`](#shaderid) - Globally unique 32-bit id, guaranteed via atomics on a static global.
- [`ShaderLoader`](#shaderloader) - The [`AssetLoader`] responsible for loading unprocessed shader assets.
- [`ShaderSettings`](#shadersettings) - Settings for loading shaders.

**Enums**

- [`ShaderImport`](#shaderimport) - A shader import, described as either an asset path or an import path.
- [`ShaderLoaderError`](#shaderloadererror) - An error encountered while loading a shader's source.
- [`ShaderRef`](#shaderref) - A reference to a shader asset.
- [`Source`](#source) - Raw shader source code.
- [`ValidateShader`](#validateshader) - Describes whether or not to perform runtime checks on shaders.

---

## bevy_shader::shader::Shader

*Struct*

An "unprocessed" shader. It can contain imports and conditional
compilation attributes.

**Fields:**
- `path: String` - The asset path of the shader.
- `source: Source` - The raw source code of the shader.
- `import_path: ShaderImport` - The path from which this shader can be imported by other shaders.
- `imports: Vec<ShaderImport>` - The import paths this shader depends on.
- `shader_defs: Vec<super::ShaderDefVal>` - Any shader defs that should be included when this module is used.
- `file_dependencies: Vec<bevy_asset::Handle<Shader>>` - Strong handles to this shader's dependencies, to prevent them
- `validate_shader: ValidateShader` - Enable or disable runtime shader validation, trading safety against speed.

**Methods:**

- `fn from_wgsl<impl Into<Cow<'static, str>>, impl Into<String>>(source: impl Trait, path: impl Trait) -> Shader` - Creates a new WGSL shader.
- `fn from_wgsl_with_defs<impl Into<Cow<'static, str>>, impl Into<String>>(source: impl Trait, path: impl Trait, shader_defs: Vec<ShaderDefVal>) -> Shader` - Creates a new WGSL shader with some given shader defs.
- `fn from_spirv<impl Into<Cow<'static, [u8]>>, impl Into<String>>(source: impl Trait, path: impl Trait) -> Shader` - Creates a new SPIR-V shader.
- `fn from_wesl<impl Into<Cow<'static, str>>, impl Into<String>>(source: impl Trait, path: impl Trait) -> Shader` - Creates a new Wesl shader.

**Traits:** Asset

**Trait Implementations:**

- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_shader::shader::ShaderId

*Struct*

Globally unique 32-bit id, guaranteed via atomics on a static global.

Note that this means the id space is process-wide, as such it may potentially be exhausted
by a combination of long-running processes and multiple bevy `World`s, at which point we panic.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new id via fetch_add atomic on a static global.

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: ::core::num::NonZero<u32>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_shader::shader::ShaderImport

*Enum*

A shader import, described as either an asset path or an import path.

**Variants:**
- `AssetPath(String)` - An asset path to a shader.
- `Custom(String)` - An import path from which a shader may be imported.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_shader::shader::ShaderLoader

*Struct*

The [`AssetLoader`] responsible for loading unprocessed shader assets.

**Unit Struct**

**Trait Implementations:**

- **AssetLoader**
  - `fn load(self: &Self, reader: & mut dyn Reader, settings: &<Self as >::Settings, load_context: & mut LoadContext) -> Result<Shader, <Self as >::Error>`
  - `fn extensions(self: &Self) -> &[&str]`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`



## bevy_shader::shader::ShaderLoaderError

*Enum*

An error encountered while loading a shader's source.

**Variants:**
- `Io(std::io::Error)`
- `Parse(alloc::string::FromUtf8Error)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: alloc::string::FromUtf8Error) -> Self`
- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## bevy_shader::shader::ShaderRef

*Enum*

A reference to a shader asset.

**Variants:**
- `Default` - Use the "default" shader for the current context.
- `Handle(bevy_asset::Handle<Shader>)` - A handle to a shader stored in the [`Assets<Shader>`](bevy_asset::Assets) resource.
- `Path(bevy_asset::AssetPath<'static>)` - An asset path leading to a shader.

**Trait Implementations:**

- **From**
  - `fn from(path: &'static str) -> Self`
- **From**
  - `fn from(path: AssetPath<'static>) -> Self`
- **From**
  - `fn from(handle: Handle<Shader>) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_shader::shader::ShaderSettings

*Struct*

Settings for loading shaders.

**Fields:**
- `shader_defs: Vec<super::ShaderDefVal>` - The shader defs to apply when this shader is loaded.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## bevy_shader::shader::Source

*Enum*

Raw shader source code.

**Variants:**
- `Wgsl(alloc::borrow::Cow<'static, str>)`
- `Wesl(alloc::borrow::Cow<'static, str>)`
- `SpirV(alloc::borrow::Cow<'static, [u8]>)`

**Methods:**

- `fn as_str(self: &Self) -> &str` - The underlying source code string, unless it is SPIR-V.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_shader::shader::ValidateShader

*Enum*

Describes whether or not to perform runtime checks on shaders.
Runtime checks can be enabled for safety at the cost of speed.
By default no runtime checks will be performed.

# Panics
Because no runtime checks are performed for spirv,
enabling `ValidateShader` for spirv will cause a panic

**Variants:**
- `Disabled` - No runtime checks for soundness (e.g. bound checking) are performed.
- `Enabled` - Enable's runtime checks for soundness (e.g. bound checking).

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



