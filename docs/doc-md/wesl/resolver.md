**wesl > resolver**

# Module: resolver

## Contents

**Structs**

- [`Constants`](#constants) - Numeric constants (WESL feature).
- [`FileResolver`](#fileresolver) - A resolver that looks for files in the filesystem.
- [`NoResolver`](#noresolver) - A resolver that never resolves anything.
- [`PackageResolver`](#packageresolver) - A resolver that only resolves module paths that refer to modules in external packages.
- [`Router`](#router) - A resolver that can dispatch imports to several sub-resolvers based on the import
- [`StandardResolver`](#standardresolver) - The resolver that implements the WESL standard.
- [`VirtualResolver`](#virtualresolver) - A resolver that resolves in-memory modules added with [`Self::add_module`].

**Traits**

- [`AsyncResolver`](#asyncresolver)
- [`ResolveFn`](#resolvefn)
- [`Resolver`](#resolver) - A Resolver implements the module resolution algorithm: it returns a module contents

---

## wesl::resolver::AsyncResolver

*Trait*

**Methods:**

- `resolve_source_async`: Async version of [`Resolver::resolve_source`].



## wesl::resolver::Constants

*Struct*

Numeric constants (WESL feature).

Numeric constants live in a special package named `constants`. This package is
*virtual*, meaning it doesn't exist on the filesystem. Constants can be accessed
by importing them: `import constants::MY_CONSTANT;`.

The type is specified by the variant of [`LiteralInstance`].
The most flexible instance type is `AbstractFloat`, since it can be implicitly converted to all scalar types.

**Methods:**

- `fn new() -> Self`
- `fn set<impl ToString, impl Into<LiteralInstance>>(self: & mut Self, name: impl Trait, value: impl Trait)`
- `fn iter(self: &Self) -> impl Trait`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wesl::resolver::FileResolver

*Struct*

A resolver that looks for files in the filesystem.

It simply translates module paths to file paths. This is the intended behavior.

**Methods:**

- `fn new<impl AsRef<Path>>(pkg_root_dir: impl Trait) -> Self` - Create a new resolver.
- `fn set_root<impl AsRef<Path>>(self: & mut Self, pkg_root_dir: impl Trait)` - Set the the package root directory which `package::` paths refer to.
- `fn set_extension(self: & mut Self, extension: &'static str)` - Look for files that ends with a different extension. Default: "wesl".

**Trait Implementations:**

- **Resolver**
  - `fn resolve_source<'a>(self: &'a Self, path: &ModulePath) -> Result<Cow<'a, str>, ResolveError>`
  - `fn display_name(self: &Self, path: &ModulePath) -> Option<String>`
  - `fn fs_path(self: &Self, path: &ModulePath) -> Result<PathBuf, ResolveError>`
  - `fn module_path(self: &Self, fs_path: &Path) -> Result<ModulePath, ResolveError>`
- **Default**
  - `fn default() -> Self`



## wesl::resolver::NoResolver

*Struct*

A resolver that never resolves anything.

Returns [`ResolveError::ModuleNotFound`] when calling [`Resolver::resolve_source`].

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Resolver**
  - `fn resolve_source<'a>(self: &'a Self, path: &ModulePath) -> Result<Cow<'a, str>, ResolveError>`



## wesl::resolver::PackageResolver

*Struct*

A resolver that only resolves module paths that refer to modules in external packages.

Register external packages with [`Self::add_package`].

**Methods:**

- `fn new() -> Self` - Create a new resolver.
- `fn add_package(self: & mut Self, pkg: &'static StaticPackage)` - Add a package to the resolver.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Resolver**
  - `fn resolve_source<'a>(self: &'a Self, path: &ModulePath) -> Result<std::borrow::Cow<'a, str>, crate::error::ResolveError>`
  - `fn canonical_path(self: &Self, path: &ModulePath) -> ModulePath`



## wesl::resolver::ResolveFn

*Trait*



## wesl::resolver::Resolver

*Trait*

A Resolver implements the module resolution algorithm: it returns a module contents
associated with a module path.

Typically implementations of [`Resolver`] only implement [`Resolver::resolve_source`].

Calls to `Resolver` functions must respect these preconditions:
* the import path must not be relative.

**Methods:**

- `resolve_source`: Try to resolve a source file identified by a module path.
- `display_name`: Get the display name of the module path. Implementing this is optional.
- `fs_path`: Get the filesystem path of the module path. Implementing this is optional.
- `module_path`: Get the module path of the filesystem path. Implementing this is optional.
- `canonical_path`: Get the canonical form of a module path.



## wesl::resolver::Router

*Struct*

A resolver that can dispatch imports to several sub-resolvers based on the import
path prefix.

Add sub-resolvers with [`Self::mount_resolver`].

This resolver is not thread-safe (not [`Send`] or [`Sync`]).

**Methods:**

- `fn new() -> Self` - Create a new resolver.
- `fn mount_resolver<impl Resolver + 'static>(self: & mut Self, prefix: ModulePath, resolver: impl Trait)` - Mount a resolver at a given path prefix.
- `fn mount_fallback_resolver<impl Resolver + 'static>(self: & mut Self, resolver: impl Trait)` - Mount a fallback resolver that is used when no other prefix match.

**Trait Implementations:**

- **Resolver**
  - `fn resolve_source<'a>(self: &'a Self, path: &ModulePath) -> Result<Cow<'a, str>, ResolveError>`
  - `fn display_name(self: &Self, path: &ModulePath) -> Option<String>`
  - `fn fs_path(self: &Self, path: &ModulePath) -> Result<PathBuf, ResolveError>`
  - `fn canonical_path(self: &Self, path: &ModulePath) -> ModulePath`
- **Default**
  - `fn default() -> Self`



## wesl::resolver::StandardResolver

*Struct*

The resolver that implements the WESL standard.

It resolves modules in external packages registered with [`Self::add_package`] and
modules in the local package with the filesystem.

**Methods:**

- `fn new<impl AsRef<Path>>(pkg_root_dir: impl Trait) -> Self` - Create a new resolver.
- `fn add_package(self: & mut Self, pkg: &'static StaticPackage)` - Add an external package.
- `fn add_constant<impl ToString, impl Into<LiteralInstance>>(self: & mut Self, name: impl Trait, value: impl Trait)` - Add a numeric constant.

**Trait Implementations:**

- **Resolver**
  - `fn resolve_source<'a>(self: &'a Self, path: &ModulePath) -> Result<Cow<'a, str>, ResolveError>`
  - `fn display_name(self: &Self, path: &ModulePath) -> Option<String>`
  - `fn fs_path(self: &Self, path: &ModulePath) -> Result<PathBuf, ResolveError>`
  - `fn module_path(self: &Self, path: &Path) -> Result<ModulePath, ResolveError>`
  - `fn canonical_path(self: &Self, path: &ModulePath) -> ModulePath`
- **Default**
  - `fn default() -> Self`



## wesl::resolver::VirtualResolver

*Struct*

A resolver that resolves in-memory modules added with [`Self::add_module`].

Use-cases are platforms that lack a filesystem (e.g. WASM), tests or
runtime-generated files.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new() -> Self` - Create a new resolver.
- `fn add_module(self: & mut Self, path: ModulePath, file: Cow<'a, str>)` - Resolve imports of `path` with the given WESL string.
- `fn add_translation_unit(self: & mut Self, path: ModulePath, translation_unit: TranslationUnit)` - Resolve imports of `path` with the given [`TranslationUnit`].
- `fn get_module(self: &Self, path: &ModulePath) -> Result<&str, ResolveError>` - Get a module registered with [`Self::add_module`].
- `fn modules(self: &Self) -> impl Trait` - Iterate over all registered modules.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Resolver**
  - `fn resolve_source<'b>(self: &'b Self, path: &ModulePath) -> Result<Cow<'b, str>, ResolveError>`



