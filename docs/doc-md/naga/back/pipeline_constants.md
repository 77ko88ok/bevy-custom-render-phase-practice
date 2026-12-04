**naga > back > pipeline_constants**

# Module: back::pipeline_constants

## Contents

**Enums**

- [`PipelineConstantError`](#pipelineconstanterror)

**Functions**

- [`process_overrides`](#process_overrides) - Compact `module` and replace all overrides with constants.

---

## naga::back::pipeline_constants::PipelineConstantError

*Enum*

**Variants:**
- `MissingValue(alloc::String)`
- `NotFound(alloc::String)`
- `SrcNeedsToBeFinite`
- `DstRangeTooSmall`
- `ConstantEvaluatorError(crate::ConstantEvaluatorError)`
- `ValidationError(crate::WithSpan<crate::ValidationError>)`
- `NegativeWorkgroupSize`
- `NegativeMeshOutputMax`

**Trait Implementations:**

- **From**
  - `fn from(source: ConstantEvaluatorError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: WithSpan<ValidationError>) -> Self`



## naga::back::pipeline_constants::process_overrides

*Function*

Compact `module` and replace all overrides with constants.

`module` must be valid. Both compaction and constant evaluation may produce
invalid results (e.g. replace an invalid expression with a constant) for
invalid modules.

If no changes are needed, this just returns `Cow::Borrowed` references to
`module` and `module_info`. Otherwise, it clones `module`, retains only the
selected entry point, compacts the module, edits its [`global_expressions`]
arena to contain only fully-evaluated expressions, and returns the
simplified module and its validation results.

The module returned has an empty `overrides` arena, and the
`global_expressions` arena contains only fully-evaluated expressions.

[`global_expressions`]: Module::global_expressions

```rust
fn process_overrides<'a>(module: &'a crate::Module, module_info: &'a crate::ModuleInfo, entry_point: Option<(ir::ShaderStage, &str)>, pipeline_constants: &super::PipelineConstants) -> Result<(alloc::borrow::Cow<'a, crate::Module>, alloc::borrow::Cow<'a, crate::ModuleInfo>), PipelineConstantError>
```



