**wgpu > api > shader_module**

# Module: api::shader_module

## Contents

**Structs**

- [`CompilationInfo`](#compilationinfo) - Compilation information for a shader module.
- [`CompilationMessage`](#compilationmessage) - A single message from the shader compilation process.
- [`ShaderModule`](#shadermodule) - Handle to a compiled shader module.
- [`ShaderModuleDescriptor`](#shadermoduledescriptor) - Descriptor for use with [`Device::create_shader_module`].
- [`SourceLocation`](#sourcelocation) - A human-readable representation for a span, tailored for text source.

**Enums**

- [`CompilationMessageType`](#compilationmessagetype) - The type of a compilation message.
- [`ShaderSource`](#shadersource) - Source of a shader module.

**Type Aliases**

- [`ShaderModuleDescriptorPassthrough`](#shadermoduledescriptorpassthrough) - Descriptor for a shader module given by any of several sources.

---

## wgpu::api::shader_module::CompilationInfo

*Struct*

Compilation information for a shader module.

Corresponds to [WebGPU `GPUCompilationInfo`](https://gpuweb.github.io/gpuweb/#gpucompilationinfo).
The source locations use bytes, and index a UTF-8 encoded string.

**Fields:**
- `messages: alloc::vec::Vec<CompilationMessage>` - The messages from the shader compilation process.

**Trait Implementations:**

- **From**
  - `fn from(value: crate::naga::error::ShaderError<crate::naga::WithSpan<crate::naga::valid::ValidationError>>) -> Self`
- **From**
  - `fn from(value: CreateShaderModuleError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: crate::naga::error::ShaderError<crate::naga::front::wgsl::ParseError>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::shader_module::CompilationMessage

*Struct*

A single message from the shader compilation process.

Roughly corresponds to [`GPUCompilationMessage`](https://www.w3.org/TR/webgpu/#gpucompilationmessage),
except that the location uses UTF-8 for all positions.

**Fields:**
- `message: alloc::string::String` - The text of the message.
- `message_type: CompilationMessageType` - The type of the message.
- `location: Option<SourceLocation>` - Where in the source code the message points at.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::shader_module::CompilationMessageType

*Enum*

The type of a compilation message.

**Variants:**
- `Error` - An error message.
- `Warning` - A warning message.
- `Info` - An informational message.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::shader_module::ShaderModule

*Struct*

Handle to a compiled shader module.

A `ShaderModule` represents a compiled shader module on the GPU. It can be created by passing
source code to [`Device::create_shader_module`]. MSL shader or SPIR-V binary can also be passed
directly using [`Device::create_shader_module_passthrough`]. Shader modules are used to define
programmable stages of a pipeline.

Corresponds to [WebGPU `GPUShaderModule`](https://gpuweb.github.io/gpuweb/#shader-module).

**Methods:**

- `fn get_compilation_info(self: &Self) -> impl Trait` - Get the compilation info for the shader module.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu::api::shader_module::ShaderModuleDescriptor

*Struct*

Descriptor for use with [`Device::create_shader_module`].

Corresponds to [WebGPU `GPUShaderModuleDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpushadermoduledescriptor).

**Generic Parameters:**
- 'a

**Fields:**
- `label: Label<'a>` - Debug label of the shader module. This will show up in graphics debuggers for easy identification.
- `source: ShaderSource<'a>` - Source code for the shader.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::shader_module::ShaderModuleDescriptorPassthrough

*Type Alias*: `wgt::CreateShaderModuleDescriptorPassthrough<'a, Label<'a>>`

Descriptor for a shader module given by any of several sources.
At least one of the shader types that may be used by the backend must be `Some`

This type is unique to the Rust API of `wgpu`. In the WebGPU specification,
only WGSL source code strings are accepted.



## wgpu::api::shader_module::ShaderSource

*Enum*

Source of a shader module.

The source will be parsed and validated.

Any necessary shader translation (e.g. from WGSL to SPIR-V or vice versa)
will be done internally by wgpu.

This type is unique to the Rust API of `wgpu`. In the WebGPU specification,
only WGSL source code strings are accepted.

**Generic Parameters:**
- 'a

**Variants:**
- `Wgsl(alloc::borrow::Cow<'a, str>)` - WGSL module as a string slice.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::shader_module::SourceLocation

*Struct*

A human-readable representation for a span, tailored for text source.

Roughly corresponds to the positional members of [`GPUCompilationMessage`][gcm] from
the WebGPU specification, except
- `offset` and `length` are in bytes (UTF-8 code units), instead of UTF-16 code units.
- `line_position` is in bytes (UTF-8 code units), and is usually not directly intended for humans.

[gcm]: https://www.w3.org/TR/webgpu/#gpucompilationmessage

**Fields:**
- `line_number: u32` - 1-based line number.
- `line_position: u32` - 1-based column in code units (in bytes) of the start of the span.
- `offset: u32` - 0-based Offset in code units (in bytes) of the start of the span.
- `length: u32` - Length in code units (in bytes) of the span.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: crate::naga::SourceLocation) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



