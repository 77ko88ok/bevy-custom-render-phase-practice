**winapi > um > handleapi**

# Module: um::handleapi

## Contents

**Functions**

- [`CloseHandle`](#closehandle)
- [`CompareObjectHandles`](#compareobjecthandles)
- [`DuplicateHandle`](#duplicatehandle)
- [`GetHandleInformation`](#gethandleinformation)
- [`SetHandleInformation`](#sethandleinformation)

**Constants**

- [`INVALID_HANDLE_VALUE`](#invalid_handle_value)

---

## winapi::um::handleapi::CloseHandle

*Function*

```rust
fn CloseHandle(hObject: HANDLE) -> BOOL
```



## winapi::um::handleapi::CompareObjectHandles

*Function*

```rust
fn CompareObjectHandles(hFirstObjectHandle: HANDLE, hSecondObjectHandle: HANDLE) -> BOOL
```



## winapi::um::handleapi::DuplicateHandle

*Function*

```rust
fn DuplicateHandle(hSourceProcessHandle: HANDLE, hSourceHandle: HANDLE, hTargetProcessHandle: HANDLE, lpTargetHandle: LPHANDLE, dwDesiredAccess: DWORD, bInheritHandle: BOOL, dwOptions: DWORD) -> BOOL
```



## winapi::um::handleapi::GetHandleInformation

*Function*

```rust
fn GetHandleInformation(hObject: HANDLE, lpdwFlags: LPDWORD) -> BOOL
```



## winapi::um::handleapi::INVALID_HANDLE_VALUE

*Constant*: `um::winnt::HANDLE`



## winapi::um::handleapi::SetHandleInformation

*Function*

```rust
fn SetHandleInformation(hObject: HANDLE, dwMask: DWORD, dwFlags: DWORD) -> BOOL
```



