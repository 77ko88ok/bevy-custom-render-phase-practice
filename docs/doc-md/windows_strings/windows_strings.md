**windows_strings**

# Module: windows_strings

## Contents

**Macros**

- [`h`](#h) - A literal HSTRING, length-prefixed wide string with a trailing null terminator.
- [`s`](#s) - A literal UTF-8 string with a trailing null terminator.
- [`w`](#w) - A literal UTF-16 wide string with a trailing null terminator.

---

## windows_strings::h

*Declarative Macro*

A literal HSTRING, length-prefixed wide string with a trailing null terminator.

```rust
macro_rules! h {
    ($s:literal) => { ... };
}
```



## windows_strings::s

*Declarative Macro*

A literal UTF-8 string with a trailing null terminator.

```rust
macro_rules! s {
    ($s:literal) => { ... };
}
```



## windows_strings::w

*Declarative Macro*

A literal UTF-16 wide string with a trailing null terminator.

```rust
macro_rules! w {
    ($s:literal) => { ... };
}
```



