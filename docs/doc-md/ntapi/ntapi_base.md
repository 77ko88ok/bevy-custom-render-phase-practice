**ntapi > ntapi_base**

# Module: ntapi_base

## Contents

**Structs**

- [`CLIENT_ID`](#client_id)
- [`CLIENT_ID32`](#client_id32)
- [`CLIENT_ID64`](#client_id64)
- [`KSYSTEM_TIME`](#ksystem_time)

**Functions**

- [`NT_FACILITY`](#nt_facility)
- [`NT_NTWIN32`](#nt_ntwin32)
- [`WIN32_FROM_NTSTATUS`](#win32_from_ntstatus)

**Constants**

- [`NT_FACILITY_MASK`](#nt_facility_mask)
- [`NT_FACILITY_SHIFT`](#nt_facility_shift)

**Type Aliases**

- [`KPRIORITY`](#kpriority)
- [`PCLIENT_ID`](#pclient_id)
- [`PCLIENT_ID32`](#pclient_id32)
- [`PCLIENT_ID64`](#pclient_id64)
- [`PKSYSTEM_TIME`](#pksystem_time)
- [`PRTL_ATOM`](#prtl_atom)
- [`RTL_ATOM`](#rtl_atom)

---

## ntapi::ntapi_base::CLIENT_ID

*Struct*

**Fields:**
- `UniqueProcess: winapi::shared::ntdef::HANDLE`
- `UniqueThread: winapi::shared::ntdef::HANDLE`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLIENT_ID`



## ntapi::ntapi_base::CLIENT_ID32

*Struct*

**Fields:**
- `UniqueProcess: winapi::shared::ntdef::ULONG`
- `UniqueThread: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLIENT_ID32`



## ntapi::ntapi_base::CLIENT_ID64

*Struct*

**Fields:**
- `UniqueProcess: winapi::shared::ntdef::ULONGLONG`
- `UniqueThread: winapi::shared::ntdef::ULONGLONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> CLIENT_ID64`



## ntapi::ntapi_base::KPRIORITY

*Type Alias*: `winapi::shared::ntdef::LONG`



## ntapi::ntapi_base::KSYSTEM_TIME

*Struct*

**Fields:**
- `LowPart: winapi::shared::ntdef::ULONG`
- `High1Time: winapi::shared::ntdef::LONG`
- `High2Time: winapi::shared::ntdef::LONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> KSYSTEM_TIME`



## ntapi::ntapi_base::NT_FACILITY

*Function*

```rust
fn NT_FACILITY(Status: winapi::shared::ntdef::NTSTATUS) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntapi_base::NT_FACILITY_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntapi_base::NT_FACILITY_SHIFT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntapi_base::NT_NTWIN32

*Function*

```rust
fn NT_NTWIN32(Status: winapi::shared::ntdef::NTSTATUS) -> bool
```



## ntapi::ntapi_base::PCLIENT_ID

*Type Alias*: `*mut CLIENT_ID`



## ntapi::ntapi_base::PCLIENT_ID32

*Type Alias*: `*mut CLIENT_ID32`



## ntapi::ntapi_base::PCLIENT_ID64

*Type Alias*: `*mut CLIENT_ID64`



## ntapi::ntapi_base::PKSYSTEM_TIME

*Type Alias*: `*mut KSYSTEM_TIME`



## ntapi::ntapi_base::PRTL_ATOM

*Type Alias*: `*mut RTL_ATOM`



## ntapi::ntapi_base::RTL_ATOM

*Type Alias*: `winapi::shared::ntdef::USHORT`



## ntapi::ntapi_base::WIN32_FROM_NTSTATUS

*Function*

```rust
fn WIN32_FROM_NTSTATUS(Status: winapi::shared::ntdef::NTSTATUS) -> winapi::shared::ntdef::ULONG
```



