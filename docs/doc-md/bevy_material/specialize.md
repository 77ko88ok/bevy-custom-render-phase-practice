**bevy_material > specialize**

# Module: specialize

## Contents

**Enums**

- [`SpecializedMeshPipelineError`](#specializedmeshpipelineerror)

**Type Aliases**

- [`BaseSpecializeFn`](#basespecializefn) - A type erased function pointer for specializing a material pipeline. The implementation is
- [`PrepassSpecializeFn`](#prepassspecializefn) - A type erased function pointer for specializing a material prepass pipeline. The implementation is
- [`UserSpecializeFn`](#userspecializefn) - A type erased function pointer for specializing a material prepass pipeline. The implementation is

---

## bevy_material::specialize::BaseSpecializeFn

*Type Alias*: `fn(...)`

A type erased function pointer for specializing a material pipeline. The implementation is
expected to:
- Look up the appropriate specializer from the world
- Downcast the erased key to the concrete key type
- Call `SpecializedMeshPipelines::specialize` with the specializer and return the resulting pipeline id



## bevy_material::specialize::PrepassSpecializeFn

*Type Alias*: `fn(...)`

A type erased function pointer for specializing a material prepass pipeline. The implementation is
expected to:
- Look up the appropriate specializer from the world
- Downcast the erased key to the concrete key type
- Call `SpecializedMeshPipelines::specialize` with the specializer and return the resulting pipeline id



## bevy_material::specialize::SpecializedMeshPipelineError

*Enum*

**Variants:**
- `MissingVertexAttribute(bevy_mesh::MissingVertexAttributeError)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: MissingVertexAttributeError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## bevy_material::specialize::UserSpecializeFn

*Type Alias*: `fn(...)`

A type erased function pointer for specializing a material prepass pipeline. The implementation is
expected to:
- Look up the appropriate specializer from the world
- Downcast the erased key to the concrete key type
- Call `SpecializedMeshPipelines::specialize` with the specializer and return the resulting pipeline id



