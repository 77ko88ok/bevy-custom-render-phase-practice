**winapi**

# Module: winapi

## Contents

**Modules**

- [`ctypes`](#ctypes) - Built in primitive types provided by the C language
- [`km`](#km) - Headers for kernel mode
- [`shared`](#shared) - Headers shared between user mode and kernel mode
- [`ucrt`](#ucrt)
- [`um`](#um) - Headers for user mode only
- [`vc`](#vc) - Headers that come with VC. Notably, these are not part of the Windows SDK.
- [`winrt`](#winrt)

**Macros**

- [`DEFINE_DEVPROPKEY`](#define_devpropkey)
- [`DEFINE_GUID`](#define_guid)
- [`DEFINE_PROPERTYKEY`](#define_propertykey)
- [`ENUM`](#enum)
- [`RIDL`](#ridl)
- [`STRUCT`](#struct)

**Traits**

- [`Class`](#class)
- [`Interface`](#interface)

---

## winapi::Class

*Trait*

**Methods:**

- `uuidof`



## winapi::DEFINE_DEVPROPKEY

*Declarative Macro*

```rust
macro_rules! DEFINE_DEVPROPKEY {
    (
        $name:ident, $l:expr, $w1:expr, $w2:expr,
        $b1:expr, $b2:expr, $b3:expr, $b4:expr, $b5:expr, $b6:expr, $b7:expr, $b8:expr,
        $pid:expr
    ) => { ... };
}
```



## winapi::DEFINE_GUID

*Declarative Macro*

```rust
macro_rules! DEFINE_GUID {
    (
        $name:ident, $l:expr, $w1:expr, $w2:expr,
        $b1:expr, $b2:expr, $b3:expr, $b4:expr, $b5:expr, $b6:expr, $b7:expr, $b8:expr
    ) => { ... };
}
```



## winapi::DEFINE_PROPERTYKEY

*Declarative Macro*

```rust
macro_rules! DEFINE_PROPERTYKEY {
    (
        $name:ident, $l:expr, $w1:expr, $w2:expr,
        $b1:expr, $b2:expr, $b3:expr, $b4:expr, $b5:expr, $b6:expr, $b7:expr, $b8:expr,
        $pid:expr
    ) => { ... };
}
```



## winapi::ENUM

*Declarative Macro*

```rust
macro_rules! ENUM {
    {enum $name:ident { $($variant:ident = $value:expr,)+ }} => { ... };
    {enum $name:ident { $variant:ident = $value:expr, $($rest:tt)* }} => { ... };
    {enum $name:ident { $variant:ident, $($rest:tt)* }} => { ... };
    {@gen $name:ident $base:ident,} => { ... };
    {@gen $name:ident $base:ident, $variant:ident = $value:expr, $($rest:tt)*} => { ... };
    {@gen $name:ident $base:ident, $variant:ident, $($rest:tt)*} => { ... };
}
```



## winapi::Interface

*Trait*

**Methods:**

- `uuidof`



## winapi::RIDL

*Declarative Macro*

```rust
macro_rules! RIDL {
    (#[uuid($l:expr, $w1:expr, $w2:expr,
        $b1:expr, $b2:expr, $b3:expr, $b4:expr, $b5:expr, $b6:expr, $b7:expr, $b8:expr)]
    class $class:ident;) => { ... };
    (#[uuid($($uuid:expr),+)]
    interface $interface:ident ($vtbl:ident) {$(
        $(#[$($attrs:tt)*])* fn $method:ident($($p:ident : $t:ty,)*) -> $rtr:ty,
    )+}) => { ... };
    (#[uuid($($uuid:expr),+)]
    interface $interface:ident ($vtbl:ident) : $pinterface:ident ($pvtbl:ident) {}) => { ... };
    (#[uuid($($uuid:expr),+)]
    interface $interface:ident ($vtbl:ident) : $pinterface:ident ($pvtbl:ident) {$(
        $(#[$($attrs:tt)*])* fn $method:ident($($p:ident : $t:ty,)*) -> $rtr:ty,
    )+}) => { ... };
    (@deref $interface:ident $pinterface:ident) => { ... };
    (@method fn $method:ident($($p:ident : $t:ty,)*) -> $rtr:ty) => { ... };
    (@method #[fixme] fn $method:ident($($p:ident : $t:ty,)*) -> $rtr:ty) => { ... };
    (@vtbl $interface:ident $vtbl:ident ($($fields:tt)*)
        $(fn $method:ident($($p:ident : $t:ty,)*) -> $rtr:ty,)*
    ) => { ... };
    (@vtbl $interface:ident $vtbl:ident ($($fields:tt)*)
        fn $method:ident($($p:ident : $t:ty,)*) -> $rtr:ty,
    $($tail:tt)*) => { ... };
    (@vtbl $interface:ident $vtbl:ident ($($fields:tt)*)
        #[fixme] fn $method:ident($($p:ident : $t:ty,)*) -> $rtr:ty,
    $($tail:tt)*) => { ... };
    (@uuid $interface:ident
        $l:expr, $w1:expr, $w2:expr,
        $b1:expr, $b2:expr, $b3:expr, $b4:expr, $b5:expr, $b6:expr, $b7:expr, $b8:expr
    ) => { ... };
    (@item $thing:item) => { ... };
}
```



## winapi::STRUCT

*Declarative Macro*

```rust
macro_rules! STRUCT {
    (#[debug] $($rest:tt)*) => { ... };
    ($(#[$attrs:meta])* struct $name:ident {
        $($field:ident: $ftype:ty,)+
    }) => { ... };
}
```



## Module: ctypes

Built in primitive types provided by the C language



## Module: km

Headers for kernel mode



## Module: shared

Headers shared between user mode and kernel mode



## Module: ucrt



## Module: um

Headers for user mode only



## Module: vc

Headers that come with VC. Notably, these are not part of the Windows SDK.



## Module: winrt



