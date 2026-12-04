**wesl > pass > import**

# Module: pass::import

## Contents

**Structs**

- [`ImportedItem`](#importeditem)

**Functions**

- [`flatten_imports`](#flatten_imports) - Flatten imports to a list.
- [`imported_item_path`](#imported_item_path) - Find the normalized module path for an identifier in source, if it refers to an external declaration.

**Type Aliases**

- [`Imports`](#imports)

---

## wesl::pass::import::ImportedItem

*Struct*

**Fields:**
- `path: ModulePath`
- `ident: Ident`
- `visibility: Visibility`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::pass::import::Imports

*Type Alias*: `std::collections::HashMap<Ident, ImportedItem>`



## wesl::pass::import::flatten_imports

*Function*

Flatten imports to a list.

```rust
fn flatten_imports(imports: &[ImportStatement], path: &ModulePath) -> Imports
```



## wesl::pass::import::imported_item_path

*Function*

Find the normalized module path for an identifier in source, if it refers to an external declaration.

Inline imports differ from import statements only in case of package imports:
the package component may refer to a local import shadowing the package name.

```rust
fn imported_item_path(ty_expr: &TypeExpression, parent_path: &ModulePath, imports: &Imports) -> Option<(ModulePath, Ident)>
```



