**naga > back > spv**

# Module: back::spv

## Contents

**Structs**

- [`DebugInfo`](#debuginfo)
- [`ImageTypeFlags`](#imagetypeflags) - Flags corresponding to the boolean(-ish) parameters to OpTypeImage.
- [`Options`](#options)
- [`PipelineOptions`](#pipelineoptions)
- [`Std140CompatTypeInfo`](#std140compattypeinfo) - Information about a type for which we have declared a std140 layout
- [`Writer`](#writer)
- [`WriterFlags`](#writerflags)

**Enums**

- [`Error`](#error)
- [`ZeroInitializeWorkgroupMemoryMode`](#zeroinitializeworkgroupmemorymode)

**Functions**

- [`supported_capabilities`](#supported_capabilities)
- [`write_vec`](#write_vec)

---

## naga::back::spv::DebugInfo

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `source_code: &'a str`
- `file_name: &'a str`
- `language: SourceLanguage`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::back::spv::Error

*Enum*

**Variants:**
- `EntryPointNotFound`
- `UnsupportedVersion(u8, u8)`
- `MissingCapabilities(&'static str, alloc::vec::Vec<Capability>)`
- `FeatureNotImplemented(&'static str)`
- `Validation(&'static str)`
- `Override`
- `ResolveArraySizeError(crate::proc::ResolveArraySizeError)`
- `SpirvVersionTooLow(u8, u8)`
- `MissingBinding(crate::ResourceBinding)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: crate::proc::ResolveArraySizeError) -> Self`



## naga::back::spv::ImageTypeFlags

*Struct*

Flags corresponding to the boolean(-ish) parameters to OpTypeImage.

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> $crate::iter::Iter<ImageTypeFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<ImageTypeFlags>` - Yield a set of contained named flags values.
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> ImageTypeFlags`
  - `fn all_named() -> ImageTypeFlags`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **BitOr**
  - `fn bitor(self: Self, other: ImageTypeFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.



## naga::back::spv::Options

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `lang_version: (u8, u8)` - (Major, Minor) target version of the SPIR-V.
- `flags: WriterFlags` - Configuration flags for the writer.
- `fake_missing_bindings: bool` - Don't panic on missing bindings. Instead use fake values for `Binding`
- `binding_map: BindingMap` - Map of resources to information about the binding.
- `capabilities: Option<crate::FastHashSet<Capability>>` - If given, the set of capabilities modules are allowed to use. Code that
- `bounds_check_policies: crate::proc::BoundsCheckPolicies` - How should generate code handle array, vector, matrix, or image texel
- `zero_initialize_workgroup_memory: ZeroInitializeWorkgroupMemoryMode` - Dictates the way workgroup variables should be zero initialized
- `force_loop_bounding: bool` - If set, loops will have code injected into them, forcing the compiler
- `ray_query_initialization_tracking: bool` - if set, ray queries will get a variable to track their state to prevent
- `trace_ray_argument_validation: bool` - If set, arguments to `traceRays` calls will be validated.
- `use_storage_input_output_16: bool` - Whether to use the `StorageInputOutput16` capability for `f16` shader I/O.
- `debug_info: Option<DebugInfo<'a>>`
- `task_dispatch_limits: Option<crate::back::TaskDispatchLimits>` - Limits to the mesh shader dispatch group a task workgroup can dispatch.
- `mesh_shader_primitive_indices_clamp: bool` - If true, naga may generate checks that the primitive indices are valid in the output.
- `emit_int_div_checks: bool` - If true (the default), integer division and modulo operations emit

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::back::spv::PipelineOptions

*Struct*

**Fields:**
- `shader_stage: crate::ShaderStage` - The stage of the entry point.
- `entry_point: alloc::string::String` - The name of the entry point.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::back::spv::Std140CompatTypeInfo

*Struct*

Information about a type for which we have declared a std140 layout
compatible variant, because the type is used in a uniform but does not
adhere to std140 requirements. The uniform will be declared using the
type `type_id`, and the result of any `Load` will be immediately converted
to the base type. This is used for matrices with 2 rows, as well as any
arrays or structs containing such matrices.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::back::spv::Writer

*Struct*

**Methods:**

- `fn new(options: &Options) -> Result<Self, Error>`
- `fn set_options(self: & mut Self, options: &Options) -> Result<(), Error>`
- `fn lang_version(self: &Self) -> (u8, u8)` - Returns `(major, minor)` of the SPIR-V language version.
- `fn write_binding(self: & mut Self, id: Word, binding: BindingDecorations)`
- `fn write_binding_struct_member(self: & mut Self, struct_id: Word, member_idx: Word, binding_info: BindingDecorations)`
- `fn map_binding(self: & mut Self, ir_module: &crate::Module, stage: crate::ShaderStage, class: spirv::StorageClass, ty: Handle<crate::Type>, binding: &crate::Binding) -> Result<BindingDecorations, Error>`
- `fn write(self: & mut Self, ir_module: &crate::Module, info: &ModuleInfo, pipeline_options: Option<&PipelineOptions>, debug_info: &Option<DebugInfo>, words: & mut Vec<Word>) -> Result<(), Error>`
- `fn get_capabilities_used(self: &Self) -> &crate::FastIndexSet<spirv::Capability>` - Return the set of capabilities the last module written used.
- `fn decorate_non_uniform_binding_array_access(self: & mut Self, id: Word) -> Result<(), Error>`



## naga::back::spv::WriterFlags

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<WriterFlags>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<WriterFlags>` - Yield a set of contained named flags values.

**Traits:** PublicFlags, Copy, Eq

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> WriterFlags`
  - `fn all_named() -> WriterFlags`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: WriterFlags) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).



## naga::back::spv::ZeroInitializeWorkgroupMemoryMode

*Enum*

**Variants:**
- `Native` - Via `VK_KHR_zero_initialize_workgroup_memory` or Vulkan 1.3
- `Polyfill` - Via assignments + barrier
- `None`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga::back::spv::supported_capabilities

*Function*

```rust
fn supported_capabilities() -> crate::valid::Capabilities
```



## naga::back::spv::write_vec

*Function*

```rust
fn write_vec(module: &crate::Module, info: &crate::valid::ModuleInfo, options: &Options, pipeline_options: Option<&PipelineOptions>) -> Result<alloc::vec::Vec<u32>, Error>
```



