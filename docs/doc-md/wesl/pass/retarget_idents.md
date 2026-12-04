**wesl > pass > retarget_idents**

# Module: pass::retarget_idents

## Contents

**Functions**

- [`retarget_idents`](#retarget_idents) - Make all identifiers that point to the same declaration refer to the same string.
- [`retarget_modules`](#retarget_modules) - Retarget used identifiers to point at the corresponding declaration.

---

## wesl::pass::retarget_idents::retarget_idents

*Function*

Make all identifiers that point to the same declaration refer to the same string.

Retarget local references to the local declaration ident and global
references to the global declaration ident. It does this by keeping track of the
local declarations scope.

Same-scope declarations with the same name will have the same identifier.
Note: this can be valid code only with `@if` conditional declarations.

```rust
fn retarget_idents(module: & mut TranslationUnit)
```



## wesl::pass::retarget_idents::retarget_modules

*Function*

Retarget used identifiers to point at the corresponding declaration.

We call this after usage analysis, because it is mutating the modules, and we want to keep
mutations and lookups separate if possible, to avoid multiple mut borrows.

# Panics

* if an identifier has no corresponding declaration.

```rust
fn retarget_modules<impl Resolver>(modules: & mut [crate::Module], used_items: &crate::UsedItems, resolver: &impl Trait)
```



