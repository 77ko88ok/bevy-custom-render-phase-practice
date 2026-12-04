**ntapi > winapi_local > um > winnt**

# Module: winapi_local::um::winnt

## Contents

**Structs**

- [`MEM_EXTENDED_PARAMETER`](#mem_extended_parameter)

**Unions**

- [`MEM_EXTENDED_PARAMETER_u`](#mem_extended_parameter_u)

**Functions**

- [`NtCurrentTeb`](#ntcurrentteb)
- [`__readfsdword`](#__readfsdword)
- [`__readgsqword`](#__readgsqword)

**Constants**

- [`MemExtendedParameterAddressRequirements`](#memextendedparameteraddressrequirements)
- [`MemExtendedParameterInvalidType`](#memextendedparameterinvalidtype)
- [`MemExtendedParameterMax`](#memextendedparametermax)
- [`MemExtendedParameterNumaNode`](#memextendedparameternumanode)
- [`MemExtendedParameterPartitionHandle`](#memextendedparameterpartitionhandle)

**Type Aliases**

- [`MEM_EXTENDED_PARAMETER_TYPE`](#mem_extended_parameter_type)
- [`PMEM_EXTENDED_PARAMETER`](#pmem_extended_parameter)
- [`PMEM_EXTENDED_PARAMETER_TYPE`](#pmem_extended_parameter_type)

---

## ntapi::winapi_local::um::winnt::MEM_EXTENDED_PARAMETER

*Struct*

**Fields:**
- `BitFields: winapi::shared::basetsd::ULONG64`
- `u: MEM_EXTENDED_PARAMETER_u`

**Methods:**

- `fn Type(self: &Self) -> ULONG64`
- `fn set_Type(self: & mut Self, val: ULONG64)`
- `fn Reserved(self: &Self) -> ULONG64`
- `fn set_Reserved(self: & mut Self, val: ULONG64)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEM_EXTENDED_PARAMETER`



## ntapi::winapi_local::um::winnt::MEM_EXTENDED_PARAMETER_TYPE

*Type Alias*: `u32`



## ntapi::winapi_local::um::winnt::MEM_EXTENDED_PARAMETER_u

*Union*

**Fields:**
- `ULong64: winapi::shared::basetsd::DWORD64`
- `Pointer: winapi::um::winnt::PVOID`
- `Size: winapi::shared::basetsd::SIZE_T`
- `Handle: winapi::um::winnt::HANDLE`
- `ULong: winapi::shared::minwindef::DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> MEM_EXTENDED_PARAMETER_u`



## ntapi::winapi_local::um::winnt::MemExtendedParameterAddressRequirements

*Constant*: `MEM_EXTENDED_PARAMETER_TYPE`



## ntapi::winapi_local::um::winnt::MemExtendedParameterInvalidType

*Constant*: `MEM_EXTENDED_PARAMETER_TYPE`



## ntapi::winapi_local::um::winnt::MemExtendedParameterMax

*Constant*: `MEM_EXTENDED_PARAMETER_TYPE`



## ntapi::winapi_local::um::winnt::MemExtendedParameterNumaNode

*Constant*: `MEM_EXTENDED_PARAMETER_TYPE`



## ntapi::winapi_local::um::winnt::MemExtendedParameterPartitionHandle

*Constant*: `MEM_EXTENDED_PARAMETER_TYPE`



## ntapi::winapi_local::um::winnt::NtCurrentTeb

*Function*

```rust
fn NtCurrentTeb() -> *mut crate::ntpebteb::TEB
```



## ntapi::winapi_local::um::winnt::PMEM_EXTENDED_PARAMETER

*Type Alias*: `*mut MEM_EXTENDED_PARAMETER`



## ntapi::winapi_local::um::winnt::PMEM_EXTENDED_PARAMETER_TYPE

*Type Alias*: `*mut MEM_EXTENDED_PARAMETER_TYPE`



## ntapi::winapi_local::um::winnt::__readfsdword

*Function*

```rust
fn __readfsdword(Offset: winapi::shared::minwindef::DWORD) -> winapi::shared::minwindef::DWORD
```



## ntapi::winapi_local::um::winnt::__readgsqword

*Function*

```rust
fn __readgsqword(Offset: winapi::shared::minwindef::DWORD) -> winapi::shared::basetsd::DWORD64
```



