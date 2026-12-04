**windows_sys**

# Module: windows_sys

## Contents

**Macros**

- [`s`](#s) - A literal UTF-8 string with a trailing null terminator.
- [`w`](#w) - A literal UTF-16 wide string with a trailing null terminator.

---

## windows_sys::s

*Declarative Macro*

A literal UTF-8 string with a trailing null terminator.

```rust
macro_rules! s {
    ($s:literal) => { ... };
}
```



## windows_sys::w

*Declarative Macro*

A literal UTF-16 wide string with a trailing null terminator.

```rust
macro_rules! w {
    ($s:literal) => { ... };
}
```



