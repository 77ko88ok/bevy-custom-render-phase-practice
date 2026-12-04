**wesl > frontend > Compiler**

# Module: frontend::Compiler

## Contents

**Functions**

- [`compile`](#compile) - Compile a WESL shader to WGSL.
- [`compile_module`](#compile_module) - Variant of [`Self::compile`] with a custom main module path.
- [`compile_root`](#compile_root) - Compile a WESL shader to WGSL.

---

## wesl::frontend::Compiler::compile

*Function*

Compile a WESL shader to WGSL.

`path` defines where to look for shader files.
It can point to a `wesl.toml` file, a directory or a shader file.

The main module (which exposes entry points, bindings and overrides) is determined from `path`:
It is the package root module if `path` points to a toml file or a directory,
otherwise it is the file that `path` points to.
See [`Self::compile_module`] to compile a different main module.

| Path         | Package root directory      | Main module                |
| ------------ | --------------------------- | -------------------------- |
| `wesl.toml`  | `root` field in `wesl.toml` | `package.wesl` in root dir |
| directory    | the directory               | `package.wesl` in root dir |
| `.wesl` file | the parent directory        | the file specified         |

Note: `.wgsl` extensions are also supported, but `.wesl` takes priority.

```rust
fn compile<impl AsRef<Path>>(self: &Self, path: impl Trait) -> Result<CompileResult, Error>
```



## wesl::frontend::Compiler::compile_module

*Function*

Variant of [`Self::compile`] with a custom main module path.

```rust
fn compile_module<impl AsRef<Path>>(self: &Self, pkg_root_dir: impl Trait, main_path: &ModulePath) -> Result<CompileResult, Error>
```



## wesl::frontend::Compiler::compile_root

*Function*

Compile a WESL shader to WGSL.

The main module defaults to the package root module.
See [`Self::compile_module`] to compile a different main module.

```rust
fn compile_root(self: &Self) -> Result<CompileResult, Error>
```



