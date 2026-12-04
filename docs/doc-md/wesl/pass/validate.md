**wesl > pass > validate**

# Module: pass::validate

## Contents

**Functions**

- [`validate_wesl`](#validate_wesl) - Validate an intermediate WESL module.
- [`validate_wgsl`](#validate_wgsl) - Validate the final output (valid WGSL).

---

## wesl::pass::validate::validate_wesl

*Function*

Validate an intermediate WESL module.

This function only checks that a WESL module is valid on its own, without looking at
external modules (imports).

It currently does not validate a lot. It checks for:
* Defined declarations: all identifiers refer to a user declaration, import or
  built-in name.
* Duplicate declarations: declarations in the same scope cannot have the same name.
  (except for unresolved conditional compilation)
* Cyclic declarations: no cycles are allowed in declarations.

```rust
fn validate_wesl(module: &wgsl_parse::syntax::TranslationUnit) -> Result<(), crate::Diagnostic<crate::Error>>
```



## wesl::pass::validate::validate_wgsl

*Function*

Validate the final output (valid WGSL).

It currently does not validate a lot. It checks for:
* Defined declarations: all identifiers refer to a user declaration or built-in name.
* Duplicate declarations: declarations in the same scope cannot have the same name.
* Cyclic declarations: no cycles are allowed in declarations.
* Function calls: call expressions must refer to a function or a type constructor.
  Check the number of arguments but not their type.

```rust
fn validate_wgsl(module: &wgsl_parse::syntax::TranslationUnit) -> Result<(), crate::Diagnostic<crate::Error>>
```



