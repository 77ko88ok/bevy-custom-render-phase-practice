**naga > proc > namer**

# Module: proc::namer

## Contents

**Structs**

- [`Namer`](#namer) - This processor assigns names to all the things in a module

**Enums**

- [`ExternalTextureNameKey`](#externaltexturenamekey) - A component of a lowered external texture.
- [`NameKey`](#namekey)

**Type Aliases**

- [`EntryPointIndex`](#entrypointindex)

---

## naga::proc::namer::EntryPointIndex

*Type Alias*: `u16`



## naga::proc::namer::ExternalTextureNameKey

*Enum*

A component of a lowered external texture.

Whereas the WGSL backend implements [`ImageClass::External`]
images directly, most other Naga backends lower them to a
collection of ordinary textures that represent individual planes
(as received from a video decoder, perhaps), together with a
struct of parameters saying how they should be cropped, sampled,
and color-converted.

This lowering means that individual globals and function
parameters in Naga IR must be split out by the backends into
collections of globals and parameters of simpler types.

A value of this enum serves as a name key for one specific
component in the lowered representation of an external texture.
That is, these keys are for variables/parameters that do not exist
in the Naga IR, only in its lowered form.

[`ImageClass::External`]: crate::ir::ImageClass::External

**Variants:**
- `Plane(usize)`
- `Params`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::proc::namer::NameKey

*Enum*

**Variants:**
- `Constant(crate::arena::Handle<crate::Constant>)`
- `Override(crate::arena::Handle<crate::Override>)`
- `GlobalVariable(crate::arena::Handle<crate::GlobalVariable>)`
- `Type(crate::arena::Handle<crate::Type>)`
- `StructMember(crate::arena::Handle<crate::Type>, u32)`
- `Function(crate::arena::Handle<crate::Function>)`
- `FunctionArgument(crate::arena::Handle<crate::Function>, u32)`
- `FunctionLocal(crate::arena::Handle<crate::Function>, crate::arena::Handle<crate::LocalVariable>)`
- `FunctionOobLocal(crate::arena::Handle<crate::Function>, crate::arena::Handle<crate::Type>)` - A local variable used by ReadZeroSkipWrite bounds-check policy
- `EntryPoint(EntryPointIndex)`
- `EntryPointLocal(EntryPointIndex, crate::arena::Handle<crate::LocalVariable>)`
- `EntryPointArgument(EntryPointIndex, u32)`
- `EntryPointOobLocal(EntryPointIndex, crate::arena::Handle<crate::Type>)` - Entry point version of `FunctionOobLocal`.
- `ExternalTextureGlobalVariable(crate::arena::Handle<crate::GlobalVariable>, ExternalTextureNameKey)` - A global variable holding a component of a lowered external texture.
- `ExternalTextureFunctionArgument(crate::arena::Handle<crate::Function>, u32, ExternalTextureNameKey)` - A function argument holding a component of a lowered external

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga::proc::namer::Namer

*Struct*

This processor assigns names to all the things in a module
that may need identifiers in a textual backend.

**Methods:**

- `fn call(self: & mut Self, label_raw: &str) -> String` - Return a new identifier based on `label_raw`.
- `fn call_or(self: & mut Self, label: &Option<String>, fallback: &str) -> String`
- `fn reset(self: & mut Self, module: &crate::Module, reserved_keywords: &'static KeywordSet, builtin_identifiers: &'static KeywordSet, reserved_keywords_case_insensitive: &'static CaseInsensitiveKeywordSet, reserved_prefixes: &[&'static str], output: & mut FastHashMap<NameKey, String>)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



