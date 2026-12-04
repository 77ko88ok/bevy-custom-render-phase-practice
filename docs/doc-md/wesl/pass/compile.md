**wesl > pass > compile**

# Module: pass::compile

## Contents

**Functions**

- [`compile`](#compile) - Default implementation of [`CompilerDriver::compile`]
- [`compile_async`](#compile_async)
- [`load_module`](#load_module) - Note: it does not call [`pass::retarget_idents`], because that must be done right after [`pass::condcomp`].
- [`load_module_async`](#load_module_async)
- [`main_entry_points`](#main_entry_points)

---

## wesl::pass::compile::compile

*Function*

Default implementation of [`CompilerDriver::compile`]

```rust
fn compile<impl CompilerDriver>(driver: & mut impl Trait) -> Result<crate::CompileResult, crate::Error>
```



## wesl::pass::compile::compile_async

*Function*

```rust
fn compile_async<impl CompilerDriver>(driver: & mut impl Trait) -> Result<crate::CompileResult, crate::Error>
```



## wesl::pass::compile::load_module

*Function*

Note: it does not call [`pass::retarget_idents`], because that must be done right after [`pass::condcomp`].

```rust
fn load_module<impl Resolver>(path: &wgsl_parse::syntax::ModulePath, resolver: &impl Trait) -> Result<wgsl_parse::syntax::TranslationUnit, crate::Error>
```



## wesl::pass::compile::load_module_async

*Function*

```rust
fn load_module_async<impl AsyncResolver>(path: &wgsl_parse::syntax::ModulePath, resolver: &impl Trait) -> Result<wgsl_parse::syntax::TranslationUnit, crate::Error>
```



## wesl::pass::compile::main_entry_points

*Function*

```rust
fn main_entry_points(main_module: &wgsl_parse::syntax::TranslationUnit) -> std::collections::HashSet<wgsl_parse::syntax::Ident>
```



