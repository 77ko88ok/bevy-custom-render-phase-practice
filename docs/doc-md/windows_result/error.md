**windows_result > error**

# Module: error

## Contents

**Structs**

- [`Error`](#error) - An error object consists of both an error code and optional detailed error information for debugging.

---

## windows_result::error::Error

*Struct*

An error object consists of both an error code and optional detailed error information for debugging.

# Extended error info and the `windows_slim_errors` configuration option

`Error` contains an [`HRESULT`] value that describes the error, as well as an optional
`IErrorInfo` COM object. The `IErrorInfo` object is a COM object that can provide detailed information
about an error, such as a text string, a `ProgID` of the originator, etc. If the error object
was originated in an WinRT component, then additional information such as a stack track may be
captured.

However, many systems based on COM do not use `IErrorInfo`. For these systems, the optional error
info within `Error` has no benefits, but has substantial costs because it increases the size of
the `Error` object, which also increases the size of `Result<T>`.

This error information can be disabled at compile time by setting `RUSTFLAGS=--cfg=windows_slim_errors`.
This removes the `IErrorInfo` support within the [`Error`] type, which has these benefits:

* It reduces the size of [`Error`] to 4 bytes (the size of [`HRESULT`]).

* It reduces the size of `Result<(), Error>` to 4 bytes, allowing it to be returned in a single
  machine register.

* The `Error` (and `Result<T, Error>`) types no longer have a [`Drop`] impl. This removes the need
  for lifetime checking and running drop code when [`Error`] and [`Result`] go out of scope. This
  significantly reduces code size for codebase that make extensive use of [`Error`].

Of course, these benefits come with a cost; you lose extended error information for those
COM objects that support it.

This is controlled by a `--cfg` option rather than a Cargo feature because this compilation
option sets a policy that applies to an entire graph of crates. Individual crates that take a
dependency on the `windows-result` crate are not in a good position to decide whether they want
slim errors or full errors.  Cargo features are meant to be additive, but specifying the size
and contents of `Error` is not a feature so much as a whole-program policy decision.

# References

* [`IErrorInfo`](https://learn.microsoft.com/en-us/windows/win32/api/oaidl/nn-oaidl-ierrorinfo)

**Methods:**

- `fn empty() -> Self` - Creates an error object without any failure information.
- `fn new<T>(code: HRESULT, message: T) -> Self` - Creates a new error object, capturing the stack and other information about the
- `fn from_hresult(code: HRESULT) -> Self` - Creates a new error object with an error code, but without additional error information.
- `fn from_thread() -> Self` - Creates a new `Error` from the Win32 error code returned by `GetLastError()`.
- `fn code(self: &Self) -> HRESULT` - The error code describing the error.
- `fn message(self: &Self) -> String` - The error message describing the error.
- `fn as_ptr(self: &Self) -> *mut core::ffi::c_void` - The error object describing the error.

**Traits:** Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(_: core::num::TryFromIntError) -> Self`
- **From**
  - `fn from(code: HRESULT) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **From**
  - `fn from(_: alloc::string::FromUtf8Error) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(_: alloc::string::FromUtf16Error) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(from: std::io::Error) -> Self`



