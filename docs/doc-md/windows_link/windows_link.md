**windows_link**

# Module: windows_link

## Contents

**Macros**

- [`link`](#link) - Defines an external function to import.

---

## windows_link::link

*Declarative Macro*

Defines an external function to import.

```rust
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => { ... };
}
```



