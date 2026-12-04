**wesl > pass > mangle**

# Module: pass::mangle

## Contents

**Functions**

- [`mangle`](#mangle) - Mangle all declarations in all modules. Should be called after `retarget_idents`.

---

## wesl::pass::mangle::mangle

*Function*

Mangle all declarations in all modules. Should be called after `retarget_idents`.

Panics if a module is already borrowed.

```rust
fn mangle<impl Mangler>(module: & mut wgsl_parse::TranslationUnit, path: &wgsl_parse::ModulePath, mangler: &impl Trait)
```



