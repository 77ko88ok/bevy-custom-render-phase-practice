**winit > error**

# Module: error

## Contents

**Structs**

- [`NotSupportedError`](#notsupportederror) - The error type for when the requested operation is not supported by the backend.
- [`OsError`](#oserror) - The error type for when the OS cannot perform the requested operation.

**Enums**

- [`EventLoopError`](#eventlooperror) - A general error that may occur while running the Winit event loop
- [`ExternalError`](#externalerror) - An error that may be generated when requesting Winit state

---

## winit::error::EventLoopError

*Enum*

A general error that may occur while running the Winit event loop

**Variants:**
- `NotSupported(NotSupportedError)` - The operation is not supported by the backend.
- `Os(OsError)` - The OS cannot perform the operation.
- `RecreationAttempt` - The event loop can't be re-created.
- `ExitFailure(i32)` - Application has exit with an error status.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **From**
  - `fn from(value: OsError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::error::ExternalError

*Enum*

An error that may be generated when requesting Winit state

**Variants:**
- `NotSupported(NotSupportedError)` - The operation is not supported by the backend.
- `Ignored` - The operation was ignored.
- `Os(OsError)` - The OS cannot perform the operation.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::error::NotSupportedError

*Struct*

The error type for when the requested operation is not supported by the backend.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## winit::error::OsError

*Struct*

The error type for when the OS cannot perform the requested operation.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



