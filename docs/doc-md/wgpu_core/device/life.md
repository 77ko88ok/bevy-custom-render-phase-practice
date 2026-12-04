**wgpu_core > device > life**

# Module: device::life

## Contents

**Enums**

- [`WaitIdleError`](#waitidleerror)

---

## wgpu_core::device::life::WaitIdleError

*Enum*

**Variants:**
- `Device(crate::DeviceError)`
- `WrongSubmissionIndex(crate::SubmissionIndex, crate::SubmissionIndex)`
- `Timeout`

**Methods:**

- `fn to_poll_error(self: &Self) -> Option<wgt::PollError>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DeviceError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



