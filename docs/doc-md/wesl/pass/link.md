**wesl > pass > link**

# Module: pass::link

## Contents

**Functions**

- [`link`](#link) - Merge all declarations into a single module.

---

## wesl::pass::link::link

*Function*

Merge all declarations into a single module.

If `used_items` is set, the final module includes only used items. Otherwise, it
includes all declarations.

```rust
fn link(modules: &[crate::pass::Module], used_items: Option<&crate::pass::UsedItems>) -> wgsl_parse::syntax::TranslationUnit
```



