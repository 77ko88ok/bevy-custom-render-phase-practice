**winapi > shared > devpropdef**

# Module: shared::devpropdef

## Contents

**Structs**

- [`DEVPROPCOMPKEY`](#devpropcompkey)
- [`DEVPROPERTY`](#devproperty)
- [`DEVPROPKEY`](#devpropkey)

**Functions**

- [`IsEqualDevPropKey`](#isequaldevpropkey)

**Constants**

- [`DEVPROPID_FIRST_USABLE`](#devpropid_first_usable)
- [`DEVPROP_FALSE`](#devprop_false)
- [`DEVPROP_MASK_TYPE`](#devprop_mask_type)
- [`DEVPROP_MASK_TYPEMOD`](#devprop_mask_typemod)
- [`DEVPROP_STORE_SYSTEM`](#devprop_store_system)
- [`DEVPROP_STORE_USER`](#devprop_store_user)
- [`DEVPROP_TRUE`](#devprop_true)
- [`DEVPROP_TYPEMOD_ARRAY`](#devprop_typemod_array)
- [`DEVPROP_TYPEMOD_LIST`](#devprop_typemod_list)
- [`DEVPROP_TYPE_BINARY`](#devprop_type_binary)
- [`DEVPROP_TYPE_BOOLEAN`](#devprop_type_boolean)
- [`DEVPROP_TYPE_BYTE`](#devprop_type_byte)
- [`DEVPROP_TYPE_CURRENCY`](#devprop_type_currency)
- [`DEVPROP_TYPE_DATE`](#devprop_type_date)
- [`DEVPROP_TYPE_DECIMAL`](#devprop_type_decimal)
- [`DEVPROP_TYPE_DEVPROPKEY`](#devprop_type_devpropkey)
- [`DEVPROP_TYPE_DEVPROPTYPE`](#devprop_type_devproptype)
- [`DEVPROP_TYPE_DOUBLE`](#devprop_type_double)
- [`DEVPROP_TYPE_EMPTY`](#devprop_type_empty)
- [`DEVPROP_TYPE_ERROR`](#devprop_type_error)
- [`DEVPROP_TYPE_FILETIME`](#devprop_type_filetime)
- [`DEVPROP_TYPE_FLOAT`](#devprop_type_float)
- [`DEVPROP_TYPE_GUID`](#devprop_type_guid)
- [`DEVPROP_TYPE_INT16`](#devprop_type_int16)
- [`DEVPROP_TYPE_INT32`](#devprop_type_int32)
- [`DEVPROP_TYPE_INT64`](#devprop_type_int64)
- [`DEVPROP_TYPE_NTSTATUS`](#devprop_type_ntstatus)
- [`DEVPROP_TYPE_NULL`](#devprop_type_null)
- [`DEVPROP_TYPE_SBYTE`](#devprop_type_sbyte)
- [`DEVPROP_TYPE_SECURITY_DESCRIPTOR`](#devprop_type_security_descriptor)
- [`DEVPROP_TYPE_SECURITY_DESCRIPTOR_STRING`](#devprop_type_security_descriptor_string)
- [`DEVPROP_TYPE_STRING`](#devprop_type_string)
- [`DEVPROP_TYPE_STRING_INDIRECT`](#devprop_type_string_indirect)
- [`DEVPROP_TYPE_STRING_LIST`](#devprop_type_string_list)
- [`DEVPROP_TYPE_UINT16`](#devprop_type_uint16)
- [`DEVPROP_TYPE_UINT32`](#devprop_type_uint32)
- [`DEVPROP_TYPE_UINT64`](#devprop_type_uint64)
- [`MAX_DEVPROP_TYPE`](#max_devprop_type)
- [`MAX_DEVPROP_TYPEMOD`](#max_devprop_typemod)

**Type Aliases**

- [`DEVPROPGUID`](#devpropguid)
- [`DEVPROPID`](#devpropid)
- [`DEVPROPSTORE`](#devpropstore)
- [`DEVPROPTYPE`](#devproptype)
- [`DEVPROP_BOOLEAN`](#devprop_boolean)
- [`PDEVPROPCOMPKEY`](#pdevpropcompkey)
- [`PDEVPROPERTY`](#pdevproperty)
- [`PDEVPROPGUID`](#pdevpropguid)
- [`PDEVPROPID`](#pdevpropid)
- [`PDEVPROPKEY`](#pdevpropkey)
- [`PDEVPROPSTORE`](#pdevpropstore)
- [`PDEVPROPTYPE`](#pdevproptype)
- [`PDEVPROP_BOOLEAN`](#pdevprop_boolean)

---

## winapi::shared::devpropdef::DEVPROPCOMPKEY

*Struct*

**Fields:**
- `Key: DEVPROPKEY`
- `Store: DEVPROPSTORE`
- `LocaleName: um::winnt::PCWSTR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DEVPROPCOMPKEY`



## winapi::shared::devpropdef::DEVPROPERTY

*Struct*

**Fields:**
- `CompKey: DEVPROPCOMPKEY`
- `Type: DEVPROPTYPE`
- `BufferSize: shared::minwindef::ULONG`
- `Buffer: um::winnt::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DEVPROPERTY`



## winapi::shared::devpropdef::DEVPROPGUID

*Type Alias*: `shared::guiddef::GUID`



## winapi::shared::devpropdef::DEVPROPID

*Type Alias*: `shared::minwindef::ULONG`



## winapi::shared::devpropdef::DEVPROPID_FIRST_USABLE

*Constant*: `DEVPROPID`



## winapi::shared::devpropdef::DEVPROPKEY

*Struct*

**Fields:**
- `fmtid: DEVPROPGUID`
- `pid: DEVPROPID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> DEVPROPKEY`



## winapi::shared::devpropdef::DEVPROPSTORE

*Type Alias*: `u32`



## winapi::shared::devpropdef::DEVPROPTYPE

*Type Alias*: `shared::minwindef::ULONG`



## winapi::shared::devpropdef::DEVPROP_BOOLEAN

*Type Alias*: `um::winnt::CHAR`



## winapi::shared::devpropdef::DEVPROP_FALSE

*Constant*: `DEVPROP_BOOLEAN`



## winapi::shared::devpropdef::DEVPROP_MASK_TYPE

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_MASK_TYPEMOD

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_STORE_SYSTEM

*Constant*: `DEVPROPSTORE`



## winapi::shared::devpropdef::DEVPROP_STORE_USER

*Constant*: `DEVPROPSTORE`



## winapi::shared::devpropdef::DEVPROP_TRUE

*Constant*: `DEVPROP_BOOLEAN`



## winapi::shared::devpropdef::DEVPROP_TYPEMOD_ARRAY

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPEMOD_LIST

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_BINARY

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_BOOLEAN

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_BYTE

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_CURRENCY

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_DATE

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_DECIMAL

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_DEVPROPKEY

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_DEVPROPTYPE

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_DOUBLE

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_EMPTY

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_ERROR

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_FILETIME

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_FLOAT

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_GUID

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_INT16

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_INT32

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_INT64

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_NTSTATUS

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_NULL

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_SBYTE

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_SECURITY_DESCRIPTOR

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_SECURITY_DESCRIPTOR_STRING

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_STRING

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_STRING_INDIRECT

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_STRING_LIST

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_UINT16

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_UINT32

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::DEVPROP_TYPE_UINT64

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::IsEqualDevPropKey

*Function*

```rust
fn IsEqualDevPropKey(a: &DEVPROPKEY, b: &DEVPROPKEY) -> bool
```



## winapi::shared::devpropdef::MAX_DEVPROP_TYPE

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::MAX_DEVPROP_TYPEMOD

*Constant*: `DEVPROPTYPE`



## winapi::shared::devpropdef::PDEVPROPCOMPKEY

*Type Alias*: `*mut DEVPROPCOMPKEY`



## winapi::shared::devpropdef::PDEVPROPERTY

*Type Alias*: `*mut DEVPROPERTY`



## winapi::shared::devpropdef::PDEVPROPGUID

*Type Alias*: `*mut shared::guiddef::GUID`



## winapi::shared::devpropdef::PDEVPROPID

*Type Alias*: `*mut shared::minwindef::ULONG`



## winapi::shared::devpropdef::PDEVPROPKEY

*Type Alias*: `*mut DEVPROPKEY`



## winapi::shared::devpropdef::PDEVPROPSTORE

*Type Alias*: `*mut DEVPROPSTORE`



## winapi::shared::devpropdef::PDEVPROPTYPE

*Type Alias*: `*mut shared::minwindef::ULONG`



## winapi::shared::devpropdef::PDEVPROP_BOOLEAN

*Type Alias*: `*mut um::winnt::CHAR`



