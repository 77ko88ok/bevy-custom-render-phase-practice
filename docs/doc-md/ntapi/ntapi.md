**ntapi**

# Module: ntapi

## Contents

**Modules**

- [`ntapi_base`](#ntapi_base)
- [`ntdbg`](#ntdbg)
- [`ntexapi`](#ntexapi)
- [`ntgdi`](#ntgdi)
- [`ntioapi`](#ntioapi)
- [`ntkeapi`](#ntkeapi)
- [`ntldr`](#ntldr)
- [`ntlpcapi`](#ntlpcapi)
- [`ntmisc`](#ntmisc)
- [`ntmmapi`](#ntmmapi)
- [`ntnls`](#ntnls)
- [`ntobapi`](#ntobapi)
- [`ntpebteb`](#ntpebteb)
- [`ntpfapi`](#ntpfapi)
- [`ntpnpapi`](#ntpnpapi)
- [`ntpoapi`](#ntpoapi)
- [`ntpsapi`](#ntpsapi)
- [`ntregapi`](#ntregapi)
- [`ntrtl`](#ntrtl)
- [`ntsam`](#ntsam)
- [`ntseapi`](#ntseapi)
- [`ntsmss`](#ntsmss)
- [`nttmapi`](#nttmapi)
- [`nttp`](#nttp)
- [`ntwow64`](#ntwow64)
- [`ntxcapi`](#ntxcapi)
- [`ntzwapi`](#ntzwapi)
- [`string`](#string)
- [`subprocesstag`](#subprocesstag)
- [`winapi_local`](#winapi_local)
- [`winsta`](#winsta)

**Macros**

- [`EXTERN`](#extern)
- [`RTL_CONTEXT_CHUNK`](#rtl_context_chunk)
- [`RTL_CONTEXT_EX_CHUNK`](#rtl_context_ex_chunk)
- [`RTL_CONTEXT_EX_LENGTH`](#rtl_context_ex_length)
- [`RTL_CONTEXT_EX_OFFSET`](#rtl_context_ex_offset)
- [`RTL_CONTEXT_LENGTH`](#rtl_context_length)
- [`RTL_CONTEXT_OFFSET`](#rtl_context_offset)

---

## ntapi::EXTERN

*Declarative Macro*

```rust
macro_rules! EXTERN {
    (extern $c:tt {$(
        fn $n:ident ($( $p:tt $(: $t:ty)?),* $(,)?) $(-> $r:ty)?;
    )+}) => { ... };
    (extern $c:tt {$(
        static mut $n:ident : $t:ty;
    )+}) => { ... };
}
```



## ntapi::RTL_CONTEXT_CHUNK

*Declarative Macro*

```rust
macro_rules! RTL_CONTEXT_CHUNK {
    ($Context:expr, $Chunk:ident) => { ... };
}
```



## ntapi::RTL_CONTEXT_EX_CHUNK

*Declarative Macro*

```rust
macro_rules! RTL_CONTEXT_EX_CHUNK {
    ($Base:expr, $Layout:expr, $Chunk:ident) => { ... };
}
```



## ntapi::RTL_CONTEXT_EX_LENGTH

*Declarative Macro*

```rust
macro_rules! RTL_CONTEXT_EX_LENGTH {
    ($ContextEx:expr, $Chunk:ident) => { ... };
}
```



## ntapi::RTL_CONTEXT_EX_OFFSET

*Declarative Macro*

```rust
macro_rules! RTL_CONTEXT_EX_OFFSET {
    ($ContextEx:expr, $Chunk:ident) => { ... };
}
```



## ntapi::RTL_CONTEXT_LENGTH

*Declarative Macro*

```rust
macro_rules! RTL_CONTEXT_LENGTH {
    ($Context:expr, $Chunk:ident) => { ... };
}
```



## ntapi::RTL_CONTEXT_OFFSET

*Declarative Macro*

```rust
macro_rules! RTL_CONTEXT_OFFSET {
    ($Context:expr, $Chunk:ident) => { ... };
}
```



## Module: ntapi_base



## Module: ntdbg



## Module: ntexapi



## Module: ntgdi



## Module: ntioapi



## Module: ntkeapi



## Module: ntldr



## Module: ntlpcapi



## Module: ntmisc



## Module: ntmmapi



## Module: ntnls



## Module: ntobapi



## Module: ntpebteb



## Module: ntpfapi



## Module: ntpnpapi



## Module: ntpoapi



## Module: ntpsapi



## Module: ntregapi



## Module: ntrtl



## Module: ntsam



## Module: ntseapi



## Module: ntsmss



## Module: nttmapi



## Module: nttp



## Module: ntwow64



## Module: ntxcapi



## Module: ntzwapi



## Module: string



## Module: subprocesstag



## Module: winapi_local



## Module: winsta



