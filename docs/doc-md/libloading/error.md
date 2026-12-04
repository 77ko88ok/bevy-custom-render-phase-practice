**libloading > error**

# Module: error

## Contents

**Structs**

- [`DlDescription`](#dldescription) - A `dlerror` error.
- [`WindowsError`](#windowserror) - A Windows API error.

**Enums**

- [`Error`](#error) - Errors.

---

## libloading::error::DlDescription

*Struct*

A `dlerror` error.

**Tuple Struct**: `()`



## libloading::error::Error

*Enum*

Errors.

**Variants:**
- `DlOpen{ desc: DlDescription }` - The `dlopen` call failed.
- `DlOpenUnknown` - The `dlopen` call failed and system did not report an error.
- `DlSym{ desc: DlDescription }` - The `dlsym` call failed.
- `DlSymUnknown` - The `dlsym` call failed and system did not report an error.
- `DlClose{ desc: DlDescription }` - The `dlclose` call failed.
- `DlCloseUnknown` - The `dlclose` call failed and system did not report an error.
- `LoadLibraryExW{ source: WindowsError }` - The `LoadLibraryW` call failed.
- `LoadLibraryExWUnknown` - The `LoadLibraryW` call failed and system did not report an error.
- `GetModuleHandleExW{ source: WindowsError }` - The `GetModuleHandleExW` call failed.
- `GetModuleHandleExWUnknown` - The `GetModuleHandleExW` call failed and system did not report an error.
- `GetProcAddress{ source: WindowsError }` - The `GetProcAddress` call failed.
- `GetProcAddressUnknown` - The `GetProcAddressUnknown` call failed and system did not report an error.
- `FreeLibrary{ source: WindowsError }` - The `FreeLibrary` call failed.
- `FreeLibraryUnknown` - The `FreeLibrary` call failed and system did not report an error.
- `IncompatibleSize` - The requested type cannot possibly work.
- `CreateCString{ source: std::ffi::NulError }` - Could not create a new CString.
- `CreateCStringWithTrailing{ source: std::ffi::FromBytesWithNulError }` - Could not create a new CString from bytes with trailing null.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn std::error::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## libloading::error::WindowsError

*Struct*

A Windows API error.

**Tuple Struct**: `()`



