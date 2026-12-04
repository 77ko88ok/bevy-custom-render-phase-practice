**wgsl_types > builtin > call_ty**

# Module: builtin::call_ty

## Contents

**Functions**

- [`type_builtin_fn`](#type_builtin_fn) - Compute the return type of calling a built-in function.

---

## wgsl_types::builtin::call_ty::type_builtin_fn

*Function*

Compute the return type of calling a built-in function.

The arguments must be [loaded][Type::loaded].

Does not include constructor built-ins, see [`type_ctor`][super::type_ctor].

Some functions are still TODO, see [`call`][super::call] for the list of functions and statuses.

```rust
fn type_builtin_fn(name: &str, tplt: Option<&[crate::TpltParam]>, args: &[crate::Type]) -> Result<Option<crate::Type>, crate::Error>
```



