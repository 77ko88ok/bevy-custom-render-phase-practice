**winapi > shared > guiddef**

# Module: shared::guiddef

## Contents

**Structs**

- [`GUID`](#guid)

**Functions**

- [`IsEqualGUID`](#isequalguid)

**Constants**

- [`IID_NULL`](#iid_null)

**Type Aliases**

- [`CLSID`](#clsid)
- [`FMTID`](#fmtid)
- [`IID`](#iid)
- [`LPCGUID`](#lpcguid)
- [`LPCLSID`](#lpclsid)
- [`LPFMTID`](#lpfmtid)
- [`LPGUID`](#lpguid)
- [`LPIID`](#lpiid)
- [`REFCLSID`](#refclsid)
- [`REFFMTID`](#reffmtid)
- [`REFGUID`](#refguid)
- [`REFIID`](#refiid)

---

## winapi::shared::guiddef::CLSID

*Type Alias*: `GUID`



## winapi::shared::guiddef::FMTID

*Type Alias*: `GUID`



## winapi::shared::guiddef::GUID

*Struct*

**Fields:**
- `Data1: ctypes::c_ulong`
- `Data2: ctypes::c_ushort`
- `Data3: ctypes::c_ushort`
- `Data4: [ctypes::c_uchar; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GUID`



## winapi::shared::guiddef::IID

*Type Alias*: `GUID`



## winapi::shared::guiddef::IID_NULL

*Constant*: `$crate::shared::guiddef::GUID`



## winapi::shared::guiddef::IsEqualGUID

*Function*

```rust
fn IsEqualGUID(g1: &GUID, g2: &GUID) -> bool
```



## winapi::shared::guiddef::LPCGUID

*Type Alias*: `*const GUID`



## winapi::shared::guiddef::LPCLSID

*Type Alias*: `*mut CLSID`



## winapi::shared::guiddef::LPFMTID

*Type Alias*: `*mut FMTID`



## winapi::shared::guiddef::LPGUID

*Type Alias*: `*mut GUID`



## winapi::shared::guiddef::LPIID

*Type Alias*: `*mut IID`



## winapi::shared::guiddef::REFCLSID

*Type Alias*: `*const IID`



## winapi::shared::guiddef::REFFMTID

*Type Alias*: `*const IID`



## winapi::shared::guiddef::REFGUID

*Type Alias*: `*const GUID`



## winapi::shared::guiddef::REFIID

*Type Alias*: `*const IID`



