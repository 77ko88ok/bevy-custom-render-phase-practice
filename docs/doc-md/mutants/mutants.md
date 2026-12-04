**mutants**

# Module: mutants

## Contents

**Proc Macros**

- [`skip`](#skip) - `cargo mutants` should not mutate functions marked with this attribute.

---

## mutants::skip

*Attribute Macro*

`cargo mutants` should not mutate functions marked with this attribute.

This can currently only be applied to functions, not modules or other syntactic constructs.

```
#[mutants::skip]
pub fn some_difficult_function() {
    // ...
}
```

This is a no-op during compilation, but is seen by cargo-mutants as it processes the source.

```rust
#[skip]
```



