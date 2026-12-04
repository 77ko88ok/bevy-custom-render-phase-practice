**windows_interface**

# Module: windows_interface

## Contents

**Proc Macros**

- [`interface`](#interface) - Defines a COM interface to call or implement.

---

## windows_interface::interface

*Attribute Macro*

Defines a COM interface to call or implement.

# Example
```rust,no_run
use windows_core::*;

#[interface("094d70d6-5202-44b8-abb8-43860da5aca2")]
unsafe trait IValue: IUnknown {
    fn GetValue(&self, value: *mut i32) -> HRESULT;
}

#[implement(IValue)]
struct Value(i32);

impl IValue_Impl for Value_Impl {
    unsafe fn GetValue(&self, value: *mut i32) -> HRESULT {
        *value = self.0;
        HRESULT(0)
    }
}

let object: IValue = Value(123).into();
// Call interface methods...
```

```rust
#[interface]
```



