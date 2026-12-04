**windows_core**

# Module: windows_core

## Contents

**Functions**

- [`factory`](#factory) - Attempts to load the factory object for the given WinRT class.

---

## windows_core::factory

*Function*

Attempts to load the factory object for the given WinRT class.
This can be used to access COM interfaces implemented on a Windows Runtime class factory.

```rust
fn factory<C, I>() -> Result<I>
```



