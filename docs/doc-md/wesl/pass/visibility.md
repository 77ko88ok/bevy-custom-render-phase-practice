**wesl > pass > visibility**

# Module: pass::visibility

## Contents

**Functions**

- [`strip_visibility`](#strip_visibility) - Remove visibility markers (`public` / `private`) in a module, i.e. make all declarations

---

## wesl::pass::visibility::strip_visibility

*Function*

Remove visibility markers (`public` / `private`) in a module, i.e. make all declarations
package-visible.

```rust
fn strip_visibility(module: & mut wgsl_parse::syntax::TranslationUnit)
```



