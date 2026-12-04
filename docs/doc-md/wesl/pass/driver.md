**wesl > pass > driver**

# Module: pass::driver

## Contents

**Structs**

- [`CompileResult`](#compileresult)

**Traits**

- [`CompilerDriver`](#compilerdriver) - Re-implementing this trait gives full control over the steps of the compilation pipeline.

---

## wesl::pass::driver::CompileResult

*Struct*

**Fields:**
- `syntax: wgsl_parse::syntax::TranslationUnit`
- `modules: Vec<crate::Module>`
- `used_items: crate::UsedItems`



## wesl::pass::driver::CompilerDriver

*Trait*

Re-implementing this trait gives full control over the steps of the compilation pipeline.
It is implemented by [`crate::Compiler`].

The steps, default-implemented in [`Self::compile`], are:

1. Load the main module.
2. Get the list declarations in the main module serving as entry points;
   they are the basis of static usage analysis.
3. Run static usage analysis: for each entry point, collect the list of declarations it depends on, transitively.
   Usage analysis returns the set of imported identifiers (defined in other modules).
4. Load missing imported modules found via usage analysis.
5. Run the previous two steps with imported modules/identifiers, until all identifiers have been usage-analyzed.
6. Assemble loaded modules into a final module.

WESL features are implemented at different steps of this pipeline:

* Conditional translation runs after module loading.
* Import resolution runs at usage analysis.
* Name mangling runs before assembly.

**Methods:**

- `main_path`: Get the path of the main module.
- `canonical_path`: Get the canonical path to a module.
- `main_entry_points`: List identifiers of declarations serving as starting point for static usage analysis.
- `module_usage_analysis`: Find declarations used in external modules which this module depends on, no matter what.
- `usage_analysis`: Find declaration names which a local declaration depends on.
- `load_module`: Get the [`TranslationUnit`] for a module at a given path.
- `link`: Assemble the list of loaded module into a final output.
- `compile`: Run the compilation pipeline.
- `load_module_async`: Async version of [`Self::load_module`].
- `compile_async`: Async version of [`Self::compile`].



