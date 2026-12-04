**wesl > resolver > VirtualResolver**

# Module: resolver::VirtualResolver

## Contents

**Functions**

- [`add_module`](#add_module) - Resolve imports of `path` with the given WESL string.

---

## wesl::resolver::VirtualResolver::add_module

*Function*

Resolve imports of `path` with the given WESL string.

The path must not be relative.

```rust
fn add_module(self: & mut Self, path: ModulePath, file: Cow<'a, str>)
```



