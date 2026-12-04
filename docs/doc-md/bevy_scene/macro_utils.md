**bevy_scene > macro_utils**

# Module: macro_utils

## Contents

**Structs**

- [`CallCounter`](#callcounter) - A counter meant to be stored in a `static` to differentiate multiple evaluations of the expression returned by [`bsn!`](crate::bsn)

**Functions**

- [`touch_type`](#touch_type) - This is used by the [`bsn!`](crate::bsn) macro to generate compile-time only references to symbols. Currently this is used

**Type Aliases**

- [`PathResolveHelper`](#pathresolvehelper) - This is used by the [`bsn!`](crate::bsn) derive to work around [this Rust limitation](https://github.com/rust-lang/rust/issues/86935).

---

## bevy_scene::macro_utils::CallCounter

*Struct*

A counter meant to be stored in a `static` to differentiate multiple evaluations of the expression returned by [`bsn!`](crate::bsn)

Required for named entity references

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new counter starting at 0
- `fn increment(self: &Self) -> u64` - Get the current count and then increment this counter by 1



## bevy_scene::macro_utils::PathResolveHelper

*Type Alias*: `T`

This is used by the [`bsn!`](crate::bsn) derive to work around [this Rust limitation](https://github.com/rust-lang/rust/issues/86935).
A fix is implemented and on track for stabilization. If it is ever implemented, we can remove this.



## bevy_scene::macro_utils::touch_type

*Function*

This is used by the [`bsn!`](crate::bsn) macro to generate compile-time only references to symbols. Currently this is used
to add IDE support for nested type names, as it allows us to pass the input Ident from the input to the output code.

```rust
fn touch_type<T>()
```



