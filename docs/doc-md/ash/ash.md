**ash**

# Module: ash

## Contents

**Modules**

- [`prelude`](#prelude)
- [`util`](#util)
- [`vk`](#vk) - Raw Vulkan bindings and types, generated from `vk.xml`

**Macros**

- [`define_handle`](#define_handle)
- [`handle_nondispatchable`](#handle_nondispatchable)
- [`match_in_struct`](#match_in_struct) - Given an immutable raw pointer to a type with an `s_type` member such as [`vk::BaseInStructure`],
- [`match_out_struct`](#match_out_struct) - Given a mutable raw pointer to a type with an `s_type` member such as [`vk::BaseOutStructure`],
- [`vk_bitflags_wrapped`](#vk_bitflags_wrapped)

**Traits**

- [`RawPtr`](#rawptr)

---

## ash::RawPtr

*Trait*

**Methods:**

- `as_raw_ptr`



## ash::define_handle

*Declarative Macro*

```rust
macro_rules! define_handle {
    ($ name : ident , $ ty : ident) => { ... };
    ($ name : ident , $ ty : ident , $ doc_link : meta) => { ... };
}
```



## ash::handle_nondispatchable

*Declarative Macro*

```rust
macro_rules! handle_nondispatchable {
    ($ name : ident , $ ty : ident) => { ... };
    ($ name : ident , $ ty : ident , $ doc_link : meta) => { ... };
}
```



## ash::match_in_struct

*Declarative Macro*

Given an immutable raw pointer to a type with an `s_type` member such as [`vk::BaseInStructure`],
match on a set of Vulkan structures. The struct will be rebound to the given variable of the
type of the given Vulkan structure.

Note that all match bodies have to be enclosed by curly braces due to macro parsing limitations.
It is unfortunately not possible to write `x @ ash::vk::SomeStruct => one_line_expression(),`.

```
let info = ash::vk::DeviceCreateInfo::default();
let info: *const ash::vk::BaseInStructure = <*const _>::cast(&info);
unsafe {
    ash::match_in_struct!(match info {
        info @ ash::vk::DeviceQueueCreateInfo => {
            dbg!(&info); // Unreachable
        }
        info @ ash::vk::DeviceCreateInfo => {
            dbg!(&info);
        }
    })
}
```

See the [`match_out_struct!`] documentation for an example with implicit return values.

```rust
macro_rules! match_in_struct {
    (match $p:ident { $($bind:ident @ $ty:path => $body:block $(,)?)+ $(_ => $any:block $(,)?)? }) => { ... };
}
```



## ash::match_out_struct

*Declarative Macro*

Given a mutable raw pointer to a type with an `s_type` member such as [`vk::BaseOutStructure`],
match on a set of Vulkan structures. The struct will be rebound to the given variable of the
type of the given Vulkan structure.

Note that all match bodies have to be enclosed by curly braces due to macro parsing limitations.
It is unfortunately not possible to write `x @ ash::vk::SomeStruct => one_line_expression(),`.

```
let mut info = ash::vk::DeviceCreateInfo::default();
let info: *mut ash::vk::BaseOutStructure = <*mut _>::cast(&mut info);
unsafe {
    ash::match_out_struct!(match info {
        info @ ash::vk::DeviceQueueCreateInfo => {
            dbg!(&info); // Unreachable
        }
        info @ ash::vk::DeviceCreateInfo => {
            dbg!(&info);
        }
    })
}
```

In addition this macro propagates implicit return values just like normal `match` blocks, as
long as a default value or expression is provided in the "any" match arm
(`_ => { some_value() }`). For the time being said arm must be wrapped in curly braces; an
expression like `_ => None` is not yet supported.

```
# let mut info = ash::vk::DeviceCreateInfo::default();
# let info: *mut ash::vk::BaseOutStructure = <*mut _>::cast(&mut info);
let device_create_flags: Option<ash::vk::DeviceCreateFlags> = unsafe {
    ash::match_out_struct!(match info {
        info @ ash::vk::DeviceQueueCreateInfo => {
            dbg!(&info); // Unreachable
            Some(ash::vk::DeviceCreateFlags::empty())
        }
        info @ ash::vk::DeviceCreateInfo => {
            dbg!(&info);
            Some(info.flags)
        }
        _ => {
            None
        }
    })
};
```

```rust
macro_rules! match_out_struct {
    (match $p:ident { $($bind:ident @ $ty:path => $body:block $(,)?)+ $(_ => $any:block $(,)?)? }) => { ... };
}
```



## Module: prelude



## Module: util



## Module: vk

Raw Vulkan bindings and types, generated from `vk.xml`



## ash::vk_bitflags_wrapped

*Declarative Macro*

```rust
macro_rules! vk_bitflags_wrapped {
    ($ name : ident , $ flag_type : ty) => { ... };
}
```



