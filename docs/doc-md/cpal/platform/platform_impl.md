**cpal > platform > platform_impl**

# Module: platform::platform_impl

## Contents

**Structs**

- [`Device`](#device) - The `Device` implementation associated with the platform's dynamically dispatched
- [`Devices`](#devices) - The `Devices` iterator associated with the platform's dynamically dispatched [`Host`]
- [`Host`](#host) - The platform's dynamically dispatched `Host` type.
- [`Stream`](#stream) - The `Stream` implementation associated with the platform's dynamically dispatched
- [`SupportedInputConfigs`](#supportedinputconfigs) - The `SupportedInputConfigs` iterator associated with the platform's dynamically
- [`SupportedOutputConfigs`](#supportedoutputconfigs) - The `SupportedOutputConfigs` iterator associated with the platform's dynamically

**Enums**

- [`DeviceInner`](#deviceinner) - Contains a platform specific [`Device`] implementation.
- [`DevicesInner`](#devicesinner) - Contains a platform specific [`Devices`] implementation.
- [`HostId`](#hostid) - Unique identifier for available hosts on the platform.
- [`HostInner`](#hostinner) - Contains a platform specific [`Host`] implementation.
- [`StreamInner`](#streaminner) - Contains a platform specific [`Stream`] implementation.

**Functions**

- [`available_hosts`](#available_hosts) - Produces a list of hosts that are currently available on the system.
- [`default_host`](#default_host) - The default host for the current compilation target platform.
- [`host_from_id`](#host_from_id) - Given a unique host identifier, initialise and produce the host if it is available.

**Constants**

- [`ALL_HOSTS`](#all_hosts) - All hosts supported by CPAL on this platform.

---

## cpal::platform::platform_impl::ALL_HOSTS

*Constant*: `&'static [HostId]`

All hosts supported by CPAL on this platform.



## cpal::platform::platform_impl::Device

*Struct*

The `Device` implementation associated with the platform's dynamically dispatched
[`Host`] type.

**Tuple Struct**: `()`

**Methods:**

- `fn as_inner(self: &Self) -> &DeviceInner` - Returns a reference to the underlying platform specific implementation of this
- `fn as_inner_mut(self: & mut Self) -> & mut DeviceInner` - Returns a mutable reference to the underlying platform specific implementation of
- `fn into_inner(self: Self) -> DeviceInner` - Returns the underlying platform specific implementation of this `Device`.

**Trait Implementations:**

- **DeviceTrait**
  - `fn name(self: &Self) -> Result<String, crate::DeviceNameError>`
  - `fn description(self: &Self) -> Result<crate::DeviceDescription, crate::DeviceNameError>`
  - `fn id(self: &Self) -> Result<crate::DeviceId, crate::DeviceIdError>`
  - `fn supports_input(self: &Self) -> bool`
  - `fn supports_output(self: &Self) -> bool`
  - `fn supported_input_configs(self: &Self) -> Result<<Self as >::SupportedInputConfigs, crate::SupportedStreamConfigsError>`
  - `fn supported_output_configs(self: &Self) -> Result<<Self as >::SupportedOutputConfigs, crate::SupportedStreamConfigsError>`
  - `fn default_input_config(self: &Self) -> Result<crate::SupportedStreamConfig, crate::DefaultStreamConfigError>`
  - `fn default_output_config(self: &Self) -> Result<crate::SupportedStreamConfig, crate::DefaultStreamConfigError>`
  - `fn build_input_stream_raw<D, E>(self: &Self, config: &crate::StreamConfig, sample_format: crate::SampleFormat, data_callback: D, error_callback: E, timeout: Option<std::time::Duration>) -> Result<<Self as >::Stream, crate::BuildStreamError>`
  - `fn build_output_stream_raw<D, E>(self: &Self, config: &crate::StreamConfig, sample_format: crate::SampleFormat, data_callback: D, error_callback: E, timeout: Option<std::time::Duration>) -> Result<<Self as >::Stream, crate::BuildStreamError>`
- **From**
  - `fn from(h: <WasapiHost as crate::traits::HostTrait>::Device) -> Self`
- **From**
  - `fn from(d: DeviceInner) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## cpal::platform::platform_impl::DeviceInner

*Enum*

Contains a platform specific [`Device`] implementation.

**Variants:**
- `Wasapi(<WasapiHost as crate::traits::HostTrait>::Device)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## cpal::platform::platform_impl::Devices

*Struct*

The `Devices` iterator associated with the platform's dynamically dispatched [`Host`]
type.

**Tuple Struct**: `()`

**Methods:**

- `fn as_inner(self: &Self) -> &DevicesInner` - Returns a reference to the underlying platform specific implementation of this
- `fn as_inner_mut(self: & mut Self) -> & mut DevicesInner` - Returns a mutable reference to the underlying platform specific implementation of
- `fn into_inner(self: Self) -> DevicesInner` - Returns the underlying platform specific implementation of this `Devices`.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **From**
  - `fn from(h: <WasapiHost as crate::traits::HostTrait>::Devices) -> Self`
- **From**
  - `fn from(d: DevicesInner) -> Self`



## cpal::platform::platform_impl::DevicesInner

*Enum*

Contains a platform specific [`Devices`] implementation.

**Variants:**
- `Wasapi(<WasapiHost as crate::traits::HostTrait>::Devices)`



## cpal::platform::platform_impl::Host

*Struct*

The platform's dynamically dispatched `Host` type.

An instance of this `Host` type may represent one of the `Host`s available
on the platform.

Use this type if you require switching between available hosts at runtime.

This type may be constructed via the [`host_from_id`] function. [`HostId`]s may
be acquired via the [`ALL_HOSTS`] const, and the [`available_hosts`] function.

**Tuple Struct**: `()`

**Methods:**

- `fn id(self: &Self) -> HostId` - The unique identifier associated with this `Host`.
- `fn as_inner(self: &Self) -> &HostInner` - Returns a reference to the underlying platform specific implementation of this
- `fn as_inner_mut(self: & mut Self) -> & mut HostInner` - Returns a mutable reference to the underlying platform specific implementation of
- `fn into_inner(self: Self) -> HostInner` - Returns the underlying platform specific implementation of this `Host`.

**Trait Implementations:**

- **Default**
  - `fn default() -> Host`
- **HostTrait**
  - `fn is_available() -> bool`
  - `fn devices(self: &Self) -> Result<<Self as >::Devices, crate::DevicesError>`
  - `fn default_input_device(self: &Self) -> Option<<Self as >::Device>`
  - `fn default_output_device(self: &Self) -> Option<<Self as >::Device>`
- **From**
  - `fn from(h: WasapiHost) -> Self`
- **From**
  - `fn from(h: HostInner) -> Self`



## cpal::platform::platform_impl::HostId

*Enum*

Unique identifier for available hosts on the platform.

Only the hosts supported by the current platform are available as enum variants.
For cross-platform code that needs to handle hosts from other platforms,
use the string representation via [`std::fmt::Display`]/[`std::str::FromStr`].

# Available Host Strings

For cross-platform matching, these host strings are available:

- `"aaudio"` - Android Audio
- `"alsa"` - Advanced Linux Sound Architecture
- `"asio"` - ASIO
- `"coreaudio"` - CoreAudio
- `"custom"` - Custom host (requires `custom` feature)
- `"emscripten"` - Emscripten
- `"jack"` - JACK Audio Connection Kit
- `"null"` - Null host
- `"wasapi"` - Windows Audio Session API
- `"webaudio"` - Web Audio API
- `"audioworklet"` - Audio Worklet

# Cross-Platform Example

```
use cpal::HostId;
use std::str::FromStr;

fn handle_host_string(host_string: &str) {
    // String matching works on all platforms
    match host_string {
        "alsa" => println!("ALSA host"),
        "coreaudio" => println!("CoreAudio host"),
        "jack" => println!("JACK host"),
        "wasapi" => println!("WASAPI host"),
        "asio" => println!("ASIO host"),
        "aaudio" => println!("AAudio host"),
        _ => println!("Other host"),
    }

    // Parse host string (may fail if host is not available on this platform)
    if let Ok(host_id) = HostId::from_str(host_string) {
        println!("Successfully parsed: {}", host_id);
    }
}
```

**Variants:**
- `Wasapi`

**Methods:**

- `fn name(self: &Self) -> &'static str`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## cpal::platform::platform_impl::HostInner

*Enum*

Contains a platform specific [`Host`] implementation.

**Variants:**
- `Wasapi(WasapiHost)`



## cpal::platform::platform_impl::Stream

*Struct*

The `Stream` implementation associated with the platform's dynamically dispatched
[`Host`] type.

**Tuple Struct**: `()`

**Methods:**

- `fn as_inner(self: &Self) -> &StreamInner` - Returns a reference to the underlying platform specific implementation of this
- `fn as_inner_mut(self: & mut Self) -> & mut StreamInner` - Returns a mutable reference to the underlying platform specific implementation of
- `fn into_inner(self: Self) -> StreamInner` - Returns the underlying platform specific implementation of this `Stream`.

**Trait Implementations:**

- **StreamTrait**
  - `fn play(self: &Self) -> Result<(), crate::PlayStreamError>`
  - `fn pause(self: &Self) -> Result<(), crate::PauseStreamError>`
- **From**
  - `fn from(h: <<WasapiHost as crate::traits::HostTrait>::Device as crate::traits::DeviceTrait>::Stream) -> Self`
- **From**
  - `fn from(s: StreamInner) -> Self`



## cpal::platform::platform_impl::StreamInner

*Enum*

Contains a platform specific [`Stream`] implementation.

**Variants:**
- `Wasapi(<<WasapiHost as crate::traits::HostTrait>::Device as crate::traits::DeviceTrait>::Stream)`



## cpal::platform::platform_impl::SupportedInputConfigs

*Struct*

The `SupportedInputConfigs` iterator associated with the platform's dynamically
dispatched [`Host`] type.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## cpal::platform::platform_impl::SupportedOutputConfigs

*Struct*

The `SupportedOutputConfigs` iterator associated with the platform's dynamically
dispatched [`Host`] type.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## cpal::platform::platform_impl::available_hosts

*Function*

Produces a list of hosts that are currently available on the system.

```rust
fn available_hosts() -> Vec<HostId>
```



## cpal::platform::platform_impl::default_host

*Function*

The default host for the current compilation target platform.

```rust
fn default_host() -> Host
```



## cpal::platform::platform_impl::host_from_id

*Function*

Given a unique host identifier, initialise and produce the host if it is available.

```rust
fn host_from_id(id: HostId) -> Result<Host, crate::HostUnavailable>
```



