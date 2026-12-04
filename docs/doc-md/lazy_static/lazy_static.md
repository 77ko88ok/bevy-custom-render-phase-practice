**lazy_static**

# Module: lazy_static

## Contents

**Macros**

- [`lazy_static`](#lazy_static)

**Functions**

- [`initialize`](#initialize) - Takes a shared reference to a lazy static and initializes

**Traits**

- [`LazyStatic`](#lazystatic) - Support trait for enabling a few common operations on lazy static values.

---

## lazy_static::LazyStatic

*Trait*

Support trait for enabling a few common operations on lazy static values.

This is implemented by each defined lazy static, and
used by the free functions in this crate.



## lazy_static::initialize

*Function*

Takes a shared reference to a lazy static and initializes
it if it has not been already.

This can be used to control the initialization point of a lazy static.

Example:

```rust
use lazy_static::lazy_static;

lazy_static! {
    static ref BUFFER: Vec<u8> = (0..255).collect();
}

fn main() {
    lazy_static::initialize(&BUFFER);

    // ...
    work_with_initialized_data(&BUFFER);
}
# fn work_with_initialized_data(_: &[u8]) {}
```

```rust
fn initialize<T>(lazy: &T)
```



## lazy_static::lazy_static

*Declarative Macro*

```rust
macro_rules! lazy_static {
    ($(#[$attr:meta])* static ref $N:ident : $T:ty = $e:expr; $($t:tt)*) => { ... };
    ($(#[$attr:meta])* pub static ref $N:ident : $T:ty = $e:expr; $($t:tt)*) => { ... };
    ($(#[$attr:meta])* pub ($($vis:tt)+) static ref $N:ident : $T:ty = $e:expr; $($t:tt)*) => { ... };
    () => { ... };
}
```



