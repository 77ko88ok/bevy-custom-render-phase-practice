**winapi > shared > minwindef**

# Module: shared::minwindef

## Contents

**Structs**

- [`FILETIME`](#filetime)

**Enums**

- [`HINSTANCE__`](#hinstance__)
- [`HKEY__`](#hkey__)
- [`HKL__`](#hkl__)
- [`HLSURF__`](#hlsurf__)
- [`HMETAFILE__`](#hmetafile__)
- [`HRGN__`](#hrgn__)
- [`HRSRC__`](#hrsrc__)
- [`HSPRITE__`](#hsprite__)
- [`HSTR__`](#hstr__)
- [`HTASK__`](#htask__)
- [`HWINSTA__`](#hwinsta__)
- [`__some_function`](#__some_function)

**Functions**

- [`HIBYTE`](#hibyte)
- [`HIWORD`](#hiword)
- [`LOBYTE`](#lobyte)
- [`LOWORD`](#loword)
- [`MAKELONG`](#makelong)
- [`MAKEWORD`](#makeword)

**Constants**

- [`FALSE`](#false)
- [`MAX_PATH`](#max_path)
- [`TRUE`](#true)

**Type Aliases**

- [`ATOM`](#atom)
- [`BOOL`](#bool)
- [`BYTE`](#byte)
- [`DWORD`](#dword)
- [`FARPROC`](#farproc) - Pointer to a function with unknown type signature.
- [`FLOAT`](#float)
- [`GLOBALHANDLE`](#globalhandle)
- [`HFILE`](#hfile)
- [`HGLOBAL`](#hglobal)
- [`HINSTANCE`](#hinstance)
- [`HKEY`](#hkey)
- [`HKL`](#hkl)
- [`HLOCAL`](#hlocal)
- [`HLSURF`](#hlsurf)
- [`HMETAFILE`](#hmetafile)
- [`HMODULE`](#hmodule)
- [`HRGN`](#hrgn)
- [`HRSRC`](#hrsrc)
- [`HSPRITE`](#hsprite)
- [`HSTR`](#hstr)
- [`HTASK`](#htask)
- [`HWINSTA`](#hwinsta)
- [`INT`](#int)
- [`LOCALHANDLE`](#localhandle)
- [`LPARAM`](#lparam)
- [`LPBOOL`](#lpbool)
- [`LPBYTE`](#lpbyte)
- [`LPCVOID`](#lpcvoid)
- [`LPDWORD`](#lpdword)
- [`LPFILETIME`](#lpfiletime)
- [`LPHANDLE`](#lphandle)
- [`LPINT`](#lpint)
- [`LPLONG`](#lplong)
- [`LPVOID`](#lpvoid)
- [`LPWORD`](#lpword)
- [`LRESULT`](#lresult)
- [`NEARPROC`](#nearproc) - Pointer to a function with unknown type signature.
- [`PBOOL`](#pbool)
- [`PBYTE`](#pbyte)
- [`PDWORD`](#pdword)
- [`PFILETIME`](#pfiletime)
- [`PFLOAT`](#pfloat)
- [`PHKEY`](#phkey)
- [`PINT`](#pint)
- [`PROC`](#proc) - Pointer to a function with unknown type signature.
- [`PSZ`](#psz)
- [`PUCHAR`](#puchar)
- [`PUINT`](#puint)
- [`PULONG`](#pulong)
- [`PUSHORT`](#pushort)
- [`PWORD`](#pword)
- [`SPHANDLE`](#sphandle)
- [`UCHAR`](#uchar)
- [`UINT`](#uint)
- [`ULONG`](#ulong)
- [`USHORT`](#ushort)
- [`WORD`](#word)
- [`WPARAM`](#wparam)

---

## winapi::shared::minwindef::ATOM

*Type Alias*: `WORD`



## winapi::shared::minwindef::BOOL

*Type Alias*: `ctypes::c_int`



## winapi::shared::minwindef::BYTE

*Type Alias*: `ctypes::c_uchar`



## winapi::shared::minwindef::DWORD

*Type Alias*: `ctypes::c_ulong`



## winapi::shared::minwindef::FALSE

*Constant*: `BOOL`



## winapi::shared::minwindef::FARPROC

*Type Alias*: `*mut __some_function`

Pointer to a function with unknown type signature.



## winapi::shared::minwindef::FILETIME

*Struct*

**Fields:**
- `dwLowDateTime: DWORD`
- `dwHighDateTime: DWORD`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> FILETIME`



## winapi::shared::minwindef::FLOAT

*Type Alias*: `ctypes::c_float`



## winapi::shared::minwindef::GLOBALHANDLE

*Type Alias*: `shared::ntdef::HANDLE`



## winapi::shared::minwindef::HFILE

*Type Alias*: `ctypes::c_int`



## winapi::shared::minwindef::HGLOBAL

*Type Alias*: `shared::ntdef::HANDLE`



## winapi::shared::minwindef::HIBYTE

*Function*

```rust
fn HIBYTE(l: WORD) -> BYTE
```



## winapi::shared::minwindef::HINSTANCE

*Type Alias*: `*mut HINSTANCE__`



## winapi::shared::minwindef::HINSTANCE__

*Enum*



## winapi::shared::minwindef::HIWORD

*Function*

```rust
fn HIWORD(l: DWORD) -> WORD
```



## winapi::shared::minwindef::HKEY

*Type Alias*: `*mut HKEY__`



## winapi::shared::minwindef::HKEY__

*Enum*



## winapi::shared::minwindef::HKL

*Type Alias*: `*mut HKL__`



## winapi::shared::minwindef::HKL__

*Enum*



## winapi::shared::minwindef::HLOCAL

*Type Alias*: `shared::ntdef::HANDLE`



## winapi::shared::minwindef::HLSURF

*Type Alias*: `*mut HLSURF__`



## winapi::shared::minwindef::HLSURF__

*Enum*



## winapi::shared::minwindef::HMETAFILE

*Type Alias*: `*mut HMETAFILE__`



## winapi::shared::minwindef::HMETAFILE__

*Enum*



## winapi::shared::minwindef::HMODULE

*Type Alias*: `HINSTANCE`



## winapi::shared::minwindef::HRGN

*Type Alias*: `*mut HRGN__`



## winapi::shared::minwindef::HRGN__

*Enum*



## winapi::shared::minwindef::HRSRC

*Type Alias*: `*mut HRSRC__`



## winapi::shared::minwindef::HRSRC__

*Enum*



## winapi::shared::minwindef::HSPRITE

*Type Alias*: `*mut HSPRITE__`



## winapi::shared::minwindef::HSPRITE__

*Enum*



## winapi::shared::minwindef::HSTR

*Type Alias*: `*mut HSTR__`



## winapi::shared::minwindef::HSTR__

*Enum*



## winapi::shared::minwindef::HTASK

*Type Alias*: `*mut HTASK__`



## winapi::shared::minwindef::HTASK__

*Enum*



## winapi::shared::minwindef::HWINSTA

*Type Alias*: `*mut HWINSTA__`



## winapi::shared::minwindef::HWINSTA__

*Enum*



## winapi::shared::minwindef::INT

*Type Alias*: `ctypes::c_int`



## winapi::shared::minwindef::LOBYTE

*Function*

```rust
fn LOBYTE(l: WORD) -> BYTE
```



## winapi::shared::minwindef::LOCALHANDLE

*Type Alias*: `shared::ntdef::HANDLE`



## winapi::shared::minwindef::LOWORD

*Function*

```rust
fn LOWORD(l: DWORD) -> WORD
```



## winapi::shared::minwindef::LPARAM

*Type Alias*: `shared::basetsd::LONG_PTR`



## winapi::shared::minwindef::LPBOOL

*Type Alias*: `*mut BOOL`



## winapi::shared::minwindef::LPBYTE

*Type Alias*: `*mut BYTE`



## winapi::shared::minwindef::LPCVOID

*Type Alias*: `*const ctypes::c_void`



## winapi::shared::minwindef::LPDWORD

*Type Alias*: `*mut DWORD`



## winapi::shared::minwindef::LPFILETIME

*Type Alias*: `*mut FILETIME`



## winapi::shared::minwindef::LPHANDLE

*Type Alias*: `*mut shared::ntdef::HANDLE`



## winapi::shared::minwindef::LPINT

*Type Alias*: `*mut ctypes::c_int`



## winapi::shared::minwindef::LPLONG

*Type Alias*: `*mut ctypes::c_long`



## winapi::shared::minwindef::LPVOID

*Type Alias*: `*mut ctypes::c_void`



## winapi::shared::minwindef::LPWORD

*Type Alias*: `*mut WORD`



## winapi::shared::minwindef::LRESULT

*Type Alias*: `shared::basetsd::LONG_PTR`



## winapi::shared::minwindef::MAKELONG

*Function*

```rust
fn MAKELONG(a: WORD, b: WORD) -> shared::ntdef::LONG
```



## winapi::shared::minwindef::MAKEWORD

*Function*

```rust
fn MAKEWORD(a: BYTE, b: BYTE) -> WORD
```



## winapi::shared::minwindef::MAX_PATH

*Constant*: `usize`



## winapi::shared::minwindef::NEARPROC

*Type Alias*: `*mut __some_function`

Pointer to a function with unknown type signature.



## winapi::shared::minwindef::PBOOL

*Type Alias*: `*mut BOOL`



## winapi::shared::minwindef::PBYTE

*Type Alias*: `*mut BYTE`



## winapi::shared::minwindef::PDWORD

*Type Alias*: `*mut DWORD`



## winapi::shared::minwindef::PFILETIME

*Type Alias*: `*mut FILETIME`



## winapi::shared::minwindef::PFLOAT

*Type Alias*: `*mut FLOAT`



## winapi::shared::minwindef::PHKEY

*Type Alias*: `*mut HKEY`



## winapi::shared::minwindef::PINT

*Type Alias*: `*mut ctypes::c_int`



## winapi::shared::minwindef::PROC

*Type Alias*: `*mut __some_function`

Pointer to a function with unknown type signature.



## winapi::shared::minwindef::PSZ

*Type Alias*: `*mut ctypes::c_char`



## winapi::shared::minwindef::PUCHAR

*Type Alias*: `*mut UCHAR`



## winapi::shared::minwindef::PUINT

*Type Alias*: `*mut ctypes::c_uint`



## winapi::shared::minwindef::PULONG

*Type Alias*: `*mut ULONG`



## winapi::shared::minwindef::PUSHORT

*Type Alias*: `*mut USHORT`



## winapi::shared::minwindef::PWORD

*Type Alias*: `*mut WORD`



## winapi::shared::minwindef::SPHANDLE

*Type Alias*: `*mut shared::ntdef::HANDLE`



## winapi::shared::minwindef::TRUE

*Constant*: `BOOL`



## winapi::shared::minwindef::UCHAR

*Type Alias*: `ctypes::c_uchar`



## winapi::shared::minwindef::UINT

*Type Alias*: `ctypes::c_uint`



## winapi::shared::minwindef::ULONG

*Type Alias*: `ctypes::c_ulong`



## winapi::shared::minwindef::USHORT

*Type Alias*: `ctypes::c_ushort`



## winapi::shared::minwindef::WORD

*Type Alias*: `ctypes::c_ushort`



## winapi::shared::minwindef::WPARAM

*Type Alias*: `shared::basetsd::UINT_PTR`



## winapi::shared::minwindef::__some_function

*Enum*



