**cpal > host > wasapi**

# Module: host::wasapi

## Contents

**Structs**

- [`Host`](#host) - The WASAPI host, the default windows host type.

---

## cpal::host::wasapi::Host

*Struct*

The WASAPI host, the default windows host type.

Note: If you use a WASAPI output device as an input device it will
transparently enable loopback mode (see
https://docs.microsoft.com/en-us/windows/win32/coreaudio/loopback-recording).

**Unit Struct**

**Methods:**

- `fn new() -> Result<Self, crate::HostUnavailable>`

**Trait Implementations:**

- **HostTrait**
  - `fn is_available() -> bool`
  - `fn devices(self: &Self) -> Result<<Self as >::Devices, DevicesError>`
  - `fn default_input_device(self: &Self) -> Option<<Self as >::Device>`
  - `fn default_output_device(self: &Self) -> Option<<Self as >::Device>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



