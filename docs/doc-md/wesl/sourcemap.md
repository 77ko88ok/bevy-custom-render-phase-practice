**wesl > sourcemap**

# Module: sourcemap

## Contents

**Structs**

- [`BasicSourceMap`](#basicsourcemap) - Basic implementation of [`SourceMap`].
- [`NoSourceMap`](#nosourcemap) - This [`SourceMap`] implementation simply does nothing and returns `None`.
- [`SourceMapEntry`](#sourcemapentry)
- [`SourceMapFile`](#sourcemapfile)
- [`SourceMapper`](#sourcemapper) - Generate a SourceMap by keeping track of loaded files and mangled identifiers.

**Traits**

- [`SourceMap`](#sourcemap) - A SourceMap is a lookup from compiled WGSL to source WESL. It translates a mangled

---

## wesl::sourcemap::BasicSourceMap

*Struct*

Basic implementation of [`SourceMap`].

**Methods:**

- `fn new() -> Self`
- `fn add_item(self: & mut Self, decl: String, entry: SourceMapEntry)`
- `fn file(self: &Self, path: &ModulePath) -> Option<&SourceMapFile>`
- `fn add_file(self: & mut Self, path: ModulePath, file: SourceMapFile)`
- `fn set_default_source(self: & mut Self, source: String)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SourceMap**
  - `fn item(self: &Self, decl: &str) -> Option<&SourceMapEntry>`
  - `fn source(self: &Self, path: &ModulePath) -> Option<&str>`
  - `fn display_name(self: &Self, path: &ModulePath) -> Option<&str>`
  - `fn default_source(self: &Self) -> Option<&str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::sourcemap::NoSourceMap

*Struct*

This [`SourceMap`] implementation simply does nothing and returns `None`.

It can be useful to pass this struct to functions requiring a sourcemap, but
you don't care about sourcemapping.

**Unit Struct**

**Trait Implementations:**

- **SourceMap**
  - `fn item(self: &Self, _decl: &str) -> Option<&SourceMapEntry>`
  - `fn source(self: &Self, _path: &ModulePath) -> Option<&str>`
  - `fn display_name(self: &Self, _path: &ModulePath) -> Option<&str>`
  - `fn default_source(self: &Self) -> Option<&str>`



## wesl::sourcemap::SourceMap

*Trait*

A SourceMap is a lookup from compiled WGSL to source WESL. It translates a mangled
name into a module path and declaration name.

Using SourceMaps improves the readability of error diagnostics, by providing needed
information to identify the originating code snippet, file name and declaration name.
It is highly recommended to use them, but they can increase the compilation memory
footprint, since they cache all loaded files.

Typically you record to a SourceMap by passing a [`SourceMapper`] as the [`Resolver`]
and [`Mangler`] when compiling code.

**Methods:**

- `item`: Get the module path and declaration name from a mangled name.
- `source`: Get a module contents.
- `display_name`: Get a module display name.
- `default_source`: Get the default module contents.



## wesl::sourcemap::SourceMapEntry

*Struct*

**Fields:**
- `path: wgsl_parse::syntax::ModulePath`
- `name: String`
- `span: Option<wgsl_parse::span::Span>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::sourcemap::SourceMapFile

*Struct*

**Fields:**
- `source: String`
- `display_name: Option<String>`
- `path: Option<std::path::PathBuf>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::sourcemap::SourceMapper

*Struct*

Generate a SourceMap by keeping track of loaded files and mangled identifiers.

`SourceMapper` is a proxy that implements [`Mangler`] and [`Resolver`]. To record a
SourceMap, invoke the compiler with this instance as both the mangler and the
resolver. Call [`SourceMapper::finish`] to get the final SourceMap once finished
recording.

**Generic Parameters:**
- 'a

**Fields:**
- `main_path: wgsl_parse::syntax::ModulePath`
- `resolver: &'a dyn Resolver`
- `mangler: &'a dyn Mangler`
- `sourcemap: std::cell::RefCell<BasicSourceMap>`

**Methods:**

- `fn new(main_path: ModulePath, resolver: &'a dyn Resolver, mangler: &'a dyn Mangler) -> Self` - Create a new `SourceMapper` from a mangler and a resolver.
- `fn finish(self: Self) -> BasicSourceMap` - Consume this and return a [`BasicSourceMap`].

**Trait Implementations:**

- **Mangler**
  - `fn mangle(self: &Self, path: &ModulePath, item: &str) -> String`
  - `fn unmangle(self: &Self, mangled: &str) -> Option<(ModulePath, String)>`
  - `fn mangle_types(self: &Self, item: &str, variant: u32, types: &[TypeExpression]) -> String`
- **Resolver**
  - `fn resolve_source(self: &Self, path: &ModulePath) -> Result<std::borrow::Cow<'a, str>, ResolveError>`
  - `fn display_name(self: &Self, path: &ModulePath) -> Option<String>`
  - `fn fs_path(self: &Self, path: &ModulePath) -> Result<PathBuf, ResolveError>`
  - `fn canonical_path(self: &Self, path: &ModulePath) -> ModulePath`



