**cpufeatures**

# Module: cpufeatures

## Contents

**Macros**

- [`new`](#new) - Create module with CPU feature detection code.

---

## cpufeatures::new

*Declarative Macro*

Create module with CPU feature detection code.

```rust
macro_rules! new {
    ($mod_name:ident, $($tf:tt),+ $(,)?) => { ... };
}
```



