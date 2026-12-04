**wesl > frontend**

# Module: frontend

## Contents

**Structs**

- [`CompileOptions`](#compileoptions) - Compilation options used by [`Compiler`].
- [`CompileResult`](#compileresult) - Result of [`Compiler::compile`].
- [`Compiler`](#compiler) - The WESL compiler.

**Enums**

- [`ManglerKind`](#manglerkind) - Declaration name mangling scheme. Used in [`CompileOptions::mangler`].

**Functions**

- [`compile`](#compile) - Standalone version of [`Compiler::compile_module`].
- [`compile_async`](#compile_async) - Async version of [`compile`].

---

## wesl::frontend::CompileOptions

*Struct*

Compilation options used by [`Compiler`].

**Fields:**
- `imports: bool` - Toggle [WESL Imports](https://github.com/webgpu-tools/wesl-spec/blob/main/Imports.md).
- `condcomp: bool` - Toggle [WESL Conditional Translation](https://github.com/webgpu-tools/wesl-spec/blob/main/ConditionalTranslation.md).
- `visibility: bool` - Toggle [WESL Visibility](https://github.com/webgpu-tools/wesl-spec/blob/main/Visibility.md)
- `generics: bool` - Toggle generics. Generics are super experimental, don't expect anything from it.
- `strip: bool` - Enable stripping (aka. Dead Code Elimination).
- `lower: bool` - Enable lowering/polyfills. This transforms the output code in various ways.
- `validate: bool` - Enable validation of individual WESL modules and of the final output.
- `sourcemap: bool` - Enable sourcemapping, which provides better error diagnostics.
- `mangler: ManglerKind` - Declaration name mangling scheme.
- `mangle_main: bool` - Enable mangling of declarations in the main module.
- `keep: Option<Vec<String>>` - If `Some`, specify a list of main module declarations to keep.
- `keep_main: bool` - If `true`, all main module declarations are preserved when stripping is enabled.
- `features: crate::Features` - Conditional Translation feature flags.
- `constants: crate::Constants` - Literal constants in the `constants` virtual module.
- `dependencies: Vec<&'static wesl_core::StaticPackage>` - Importable packages dependencies.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::frontend::CompileResult

*Struct*

Result of [`Compiler::compile`].

This type contains the resulting WGSL syntax tree, the sourcemap (if enabled),
and the list of used modules/declarations.

It implements [`std::fmt::Display`], call `to_string()` to get the compiled WGSL.

**Fields:**
- `syntax: wgsl_parse::TranslationUnit` - The syntax tree of the resulting
- `modules: Vec<crate::Module>`
- `sourcemap: Option<crate::BasicSourceMap>`
- `used_items: crate::UsedItems`

**Methods:**

- `fn write_to_file<impl AsRef<Path>>(self: &Self, path: impl Trait) -> std::io::Result<()>` - Write the compiled result to a file.
- `fn emit_rerun_if_changed(self: &Self)` - Emit `rerun-if-changed` instructions so the build script reruns only if the
- `fn write_artifact(self: &Self, artifact_name: &str)` - Write the result in rust's `OUT_DIR`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wesl::frontend::Compiler

*Struct*

The WESL compiler.

# Basic Usage

```rust
# use wesl::{Compiler, resolver::VirtualResolver};
#
let compiler = Compiler::default();
#
# // just adding a virtual file here so the doctest runs without a filesystem
# let mut resolver = VirtualResolver::new();
# let shader_string = "fn my_fn() {\n\n}\n";
# resolver.add_module("package::path::to::shader".parse().unwrap(), shader_string.into());
# let mut compiler = compiler.with_resolver(resolver);
# compiler.options.keep_main = true; // prevent dead code elimination
#
let wgsl_string = compiler
    .compile("path/to/shader.wgsl")
    .inspect_err(|e| eprintln!("{e}")) // pretty-print errors
    .unwrap()
    .to_string();
#
# assert!(wgsl_string == shader_string);
```

**Generic Parameters:**
- R

**Fields:**
- `options: CompileOptions`
- `resolver: R`

**Methods:**

- `fn compile<impl AsRef<Path>>(self: &Self, path: impl Trait) -> Result<CompileResult, Error>` - Compile a WESL shader to WGSL.
- `fn compile_module<impl AsRef<Path>>(self: &Self, pkg_root_dir: impl Trait, main_path: &ModulePath) -> Result<CompileResult, Error>` - Variant of [`Self::compile`] with a custom main module path.
- `fn compile_async(self: &Self, path: &Path) -> Result<CompileResult, Error>` - Async version of [`Self::compile`].
- `fn compile_module_async<impl AsRef<Path>>(self: &Self, pkg_root_dir: impl Trait, main_path: &ModulePath) -> Result<CompileResult, Error>` - Async version of [`Self::compile_module`].
- `fn new_with_resolver(options: CompileOptions, resolver: R) -> Self` - Shorthand for `Compiler::new(options).with_resolver(resolver)`.
- `fn new(options: CompileOptions) -> Self` - Create a new compiler.
- `fn compile_root(self: &Self) -> Result<CompileResult, Error>` - Compile a WESL shader to WGSL.
- `fn compile_module(self: &Self, main_path: &ModulePath) -> Result<CompileResult, Error>` - Variant of [`Self::compile`] with a custom main module path.
- `fn compile<impl AsRef<Path>>(self: &Self, fs_main_path: impl Trait) -> Result<CompileResult, Error>` - Variant of [`Self::compile_root`] with a custom main module path.
- `fn compile_root_async(self: &Self) -> Result<CompileResult, Error>` - Async version of [`Self::compile_root`].
- `fn compile_module_async(self: &Self, main_path: &ModulePath) -> Result<CompileResult, Error>` - Async version of [`Self::compile_module`].
- `fn compile_async<impl AsRef<Path>>(self: &Self, fs_main_path: &impl Trait) -> Result<CompileResult, Error>` - Async version of [`Self::compile`].
- `fn with_resolver<R2>(self: Self, resolver: R2) -> Compiler<R2>` - Set the compilation [`crate::Resolver`] or [`crate::AsyncResolver`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::frontend::ManglerKind

*Enum*

Declaration name mangling scheme. Used in [`CompileOptions::mangler`].

**Variants:**
- `Escape` - Escaped path mangler.
- `Hash` - Hash mangler.
- `Unicode` - Make valid identifiers with unicode "confusables" characters.
- `None` - Disable mangling. (warning: will break shaders if case of name conflicts!)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::frontend::compile

*Function*

Standalone version of [`Compiler::compile_module`].

```rust
fn compile<impl Resolver>(main_path: &wgsl_parse::ModulePath, options: &CompileOptions, resolver: &impl Trait) -> Result<CompileResult, crate::Error>
```



## wesl::frontend::compile_async

*Function*

Async version of [`compile`].

```rust
fn compile_async<impl Resolver>(main_path: &wgsl_parse::ModulePath, options: &CompileOptions, resolver: &impl Trait) -> Result<CompileResult, crate::Error>
```



