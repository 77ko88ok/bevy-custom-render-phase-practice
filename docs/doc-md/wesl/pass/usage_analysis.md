**wesl > pass > usage_analysis**

# Module: pass::usage_analysis

## Contents

**Structs**

- [`Module`](#module)
- [`UsedItems`](#useditems)

**Functions**

- [`module_usage_analysis`](#module_usage_analysis) - Find declarations used in external modules which this module depends on, no matter what.
- [`usage_analysis`](#usage_analysis) - Find declaration names which a local declaration depends on.

---

## wesl::pass::usage_analysis::Module

*Struct*

**Fields:**
- `syntax: TranslationUnit`
- `path: ModulePath`
- `imports: crate::Imports`

**Methods:**

- `fn new(path: ModulePath, syntax: TranslationUnit) -> Self`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::pass::usage_analysis::UsedItems

*Struct*

**Methods:**

- `fn new() -> Self`
- `fn get_module(self: &Self, path: &ModulePath) -> Option<&HashMap<Ident, Visibility>>`
- `fn contains_module(self: &Self, path: &ModulePath) -> bool`
- `fn get_ident(self: &Self, path: &ModulePath, ident: &Ident) -> Option<Visibility>`
- `fn get_name(self: &Self, path: &ModulePath, name: &str) -> Option<(Ident, Visibility)>`
- `fn insert_module(self: & mut Self, path: ModulePath, idents: HashMap<Ident, Visibility>) -> bool` - Returns true if inserted.
- `fn insert_ident(self: & mut Self, path: ModulePath, ident: Ident, visibility: Visibility) -> bool` - Returns true if inserted.
- `fn remove_module(self: & mut Self, path: &ModulePath) -> bool` - Returns true if deleted.
- `fn is_empty(self: & mut Self) -> bool`
- `fn iter(self: &Self) -> impl Trait`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wesl::pass::usage_analysis::module_usage_analysis

*Function*

Find declarations used in external modules which this module depends on, no matter what.

Currently, only items referenced by module-scope `const_assert`s are always included.

See [`usage_analysis`].

```rust
fn module_usage_analysis(module: &Module, already_used: & mut UsedItems, to_analyze: & mut UsedItems, ignore_visibility: bool) -> Result<(), crate::error::UsageError>
```



## wesl::pass::usage_analysis::usage_analysis

*Function*

Find declaration names which a local declaration depends on.

Adds *external* referenced idents to `to_analyze` with their minimum required visibility.
Perform usage analysis recursively with *local* referenced idents, and adds them to `already_used`
with their declaration visibility.
So at the end of the call, `to_analyze` contains incomplete usage analysis which needs to continue
in a separate module. `already_used` contains finished analysis.

`min_vis` is the minimum visibility requirement for the declaration.

Returns [`UsageError::NotFound`] if the declaration is not found.
Returns [`UsageError::Visibility`] if the declaration is found, but does not have the
required visibility.

```rust
fn usage_analysis(module: &Module, decl_name: &str, min_vis: Visibility, already_used: & mut UsedItems, to_analyze: & mut UsedItems, ignore_visibility: bool) -> Result<(), crate::error::UsageError>
```



