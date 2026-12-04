**windows_targets**

# Module: windows_targets

## Contents

**Macros**

- [`link`](#link) - Defines an external function to import.

---

## windows_targets::link

*Declarative Macro*

Defines an external function to import.

```rust
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? $(#[$doc:meta])? fn $($function:tt)*) => { ... };
}
```



