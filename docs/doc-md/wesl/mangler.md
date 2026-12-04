**wesl > mangler**

# Module: mangler

## Contents

**Structs**

- [`CacheMangler`](#cachemangler) - A mangler that remembers and can unmangle.
- [`EscapeMangler`](#escapemangler) - A mangler that replaces `::` with `_` and prefixes components with the number of `_`
- [`HashMangler`](#hashmangler) - A mangler that hashes the module path.
- [`NoMangler`](#nomangler) - A mangler that just returns the identifier as-is (no mangling).
- [`UnicodeMangler`](#unicodemangler) - A mangler that uses cryptic unicode symbols that look like :, < and >

**Traits**

- [`Mangler`](#mangler) - A name mangler is responsible for renaming import-qualified identifiers into valid

---

## wesl::mangler::CacheMangler

*Struct*

A mangler that remembers and can unmangle.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn new(mangler: &'a T) -> Self`

**Trait Implementations:**

- **Mangler**
  - `fn mangle(self: &Self, path: &ModulePath, item: &str) -> String`
  - `fn unmangle(self: &Self, mangled: &str) -> Option<(ModulePath, String)>`



## wesl::mangler::EscapeMangler

*Struct*

A mangler that replaces `::` with `_` and prefixes components with the number of `_`
they contain.
e.g. `foo::bar_baz item => foo__1bar_baz_item`

This is WESL's default mangler.

If a component contains `_`, it is prefixed by `_`, followed by the number of `_`.
This scheme guarantees that paths can be unambiguously mangled and unmangled.

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Mangler**
  - `fn mangle(self: &Self, path: &ModulePath, item: &str) -> String`
  - `fn unmangle(self: &Self, mangled: &str) -> Option<(ModulePath, String)>` - This function does not check that the module names are valid. Unmangling invalid



## wesl::mangler::HashMangler

*Struct*

A mangler that hashes the module path.
e.g. `foo::bar::baz item => item_32938483840293402930392`

**Unit Struct**

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mangler**
  - `fn mangle(self: &Self, path: &ModulePath, item: &str) -> String`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::mangler::Mangler

*Trait*

A name mangler is responsible for renaming import-qualified identifiers into valid
WGSL identifiers.

`Mangler` implementations must respect the following constraints:
* A pair {path, item} (aka. fully-qualified name) must be associated with a unique mangled name.
* A mangled name must be associated with a unique pair {path, item} (or at least, the risk of
  a collision must be negligible).
* The mangled name must be a valid WGSL identifier.

Calls to `Mangler::mangle` must respect these preconditions:
* the item must be a valid WGSL identifier.

# WESL Reference
spec: [NameMangling.md](https://github.com/webgpu-tools/wesl-spec/blob/main/NameMangling.md)

**Methods:**

- `mangle`: Turn an import path and item name into a mangled WGSL identifier.
- `unmangle`: Reverse the [`Mangler::mangle`] operation. Implementing this is optional.
- `mangle_types`: Used for generics. Is experimental. Implementing is optional.



## wesl::mangler::NoMangler

*Struct*

A mangler that just returns the identifier as-is (no mangling).
e.g. `foo::bar::baz item => item`

Warning: this mangler is not spec-compliant. It can cause name collisions.

**Unit Struct**

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Mangler**
  - `fn mangle(self: &Self, _path: &ModulePath, item: &str) -> String`
- **Default**
  - `fn default() -> Self`



## wesl::mangler::UnicodeMangler

*Struct*

A mangler that uses cryptic unicode symbols that look like :, < and >
e.g. `foo::bar::baz array<f32,2> => foo::bar::baz::arrayᐸf32ˏ2ᐳ`

Very unlikely to collide unless using U+02D0 characters.

# Panics
if the TypeExpression is not normalized (i.e. contains only identifiers and literals)

**Unit Struct**

**Trait Implementations:**

- **Mangler**
  - `fn mangle(self: &Self, path: &ModulePath, item: &str) -> String`
  - `fn unmangle(self: &Self, mangled: &str) -> Option<(ModulePath, String)>`
  - `fn mangle_types(self: &Self, item: &str, _variant: u32, types: &[TypeExpression]) -> String`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



