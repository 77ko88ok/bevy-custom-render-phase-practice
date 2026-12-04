**windows_result > hresult**

# Module: hresult

## Contents

**Structs**

- [`HRESULT`](#hresult) - An error code value returned by most COM functions.

---

## windows_result::hresult::HRESULT

*Struct*

An error code value returned by most COM functions.

**Tuple Struct**: `(i32)`

**Methods:**

- `fn is_ok(self: Self) -> bool` - Returns [`true`] if `self` is a success code.
- `fn is_err(self: Self) -> bool` - Returns [`true`] if `self` is a failure code.
- `fn unwrap(self: Self)` - Asserts that `self` is a success code.
- `fn ok(self: Self) -> Result<()>` - Converts the [`HRESULT`] to [`Result<()>`][Result<_>].
- `fn map<F, T>(self: Self, op: F) -> Result<T>` - Calls `op` if `self` is a success code, otherwise returns [`HRESULT`]
- `fn and_then<F, T>(self: Self, op: F) -> Result<T>` - Calls `op` if `self` is a success code, otherwise returns [`HRESULT`]
- `fn message(self: Self) -> String` - The error message describing the error.
- `fn from_thread() -> Self` - Creates a new `HRESULT` from the Win32 error code returned by `GetLastError()`.
- `fn from_win32(error: u32) -> Self` - Maps a Win32 error code to an HRESULT value.
- `fn from_nt(error: i32) -> Self` - Maps an NT error code to an HRESULT value.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(error: Error) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(result: Result<T>) -> Self`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



