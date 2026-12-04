**cpal > error**

# Module: error

## Contents

**Structs**

- [`BackendSpecificError`](#backendspecificerror) - Some error has occurred that is specific to the backend from which it was produced.
- [`HostUnavailable`](#hostunavailable) - The requested host, although supported on this platform, is unavailable.

**Enums**

- [`BuildStreamError`](#buildstreamerror) - Error that can happen when creating a [`Stream`](crate::Stream).
- [`DefaultStreamConfigError`](#defaultstreamconfigerror) - May occur when attempting to request the default input or output stream format from a [`Device`](crate::Device).
- [`DeviceIdError`](#deviceiderror) - An error that may occur while attempting to retrieve a device ID.
- [`DeviceNameError`](#devicenameerror) - An error that may occur while attempting to retrieve a device name.
- [`DevicesError`](#deviceserror) - An error that might occur while attempting to enumerate the available devices on a system.
- [`PauseStreamError`](#pausestreamerror) - Errors that might occur when calling [`Stream::pause()`](crate::traits::StreamTrait::pause).
- [`PlayStreamError`](#playstreamerror) - Errors that might occur when calling [`Stream::play()`](crate::traits::StreamTrait::play).
- [`StreamError`](#streamerror) - Errors that might occur while a stream is running.
- [`SupportedStreamConfigsError`](#supportedstreamconfigserror) - Error that can happen when enumerating the list of supported formats.

---

## cpal::error::BackendSpecificError

*Struct*

Some error has occurred that is specific to the backend from which it was produced.

This error is often used as a catch-all in cases where:

- It is unclear exactly what error might be produced by the backend API.
- It does not make sense to add a variant to the enclosing error type.
- No error was expected to occur at all, but we return an error to avoid the possibility of a
  `panic!` caused by some unforeseen or unknown reason.

**Note:** If you notice a `BackendSpecificError` that you believe could be better handled in a
cross-platform manner, please create an issue at <https://github.com/RustAudio/cpal/issues>
with details about your use case, the backend you're using, and the error message. Or submit
a pull request with a patch that adds the necessary error variant to the appropriate error enum.

**Fields:**
- `description: String`

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(error: windows::core::Error) -> Self`



## cpal::error::BuildStreamError

*Enum*

Error that can happen when creating a [`Stream`](crate::Stream).

**Variants:**
- `DeviceNotAvailable` - The device no longer exists. This can happen if the device is disconnected while the
- `StreamConfigNotSupported` - The specified stream configuration is not supported.
- `InvalidArgument` - We called something the C-Layer did not understand
- `StreamIdOverflow` - Occurs if adding a new Stream ID would cause an integer overflow.
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## cpal::error::DefaultStreamConfigError

*Enum*

May occur when attempting to request the default input or output stream format from a [`Device`](crate::Device).

**Variants:**
- `DeviceNotAvailable` - The device no longer exists. This can happen if the device is disconnected while the
- `StreamTypeNotSupported` - Returned if e.g. the default input format was requested on an output-only audio device.
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## cpal::error::DeviceIdError

*Enum*

An error that may occur while attempting to retrieve a device ID.

**Variants:**
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.
- `UnsupportedPlatform`

**Traits:** Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## cpal::error::DeviceNameError

*Enum*

An error that may occur while attempting to retrieve a device name.

**Variants:**
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Error, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## cpal::error::DevicesError

*Enum*

An error that might occur while attempting to enumerate the available devices on a system.

**Variants:**
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Error, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## cpal::error::HostUnavailable

*Struct*

The requested host, although supported on this platform, is unavailable.

**Unit Struct**

**Traits:** Copy, Error, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`



## cpal::error::PauseStreamError

*Enum*

Errors that might occur when calling [`Stream::pause()`](crate::traits::StreamTrait::pause).

As of writing this, only macOS may immediately return an error while calling this method. This
is because both the alsa and wasapi backends only enqueue these commands and do not process
them immediately.

**Variants:**
- `DeviceNotAvailable` - The device associated with the stream is no longer available.
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Error, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`



## cpal::error::PlayStreamError

*Enum*

Errors that might occur when calling [`Stream::play()`](crate::traits::StreamTrait::play).

As of writing this, only macOS may immediately return an error while calling this method. This
is because both the alsa and wasapi backends only enqueue these commands and do not process
them immediately.

**Variants:**
- `DeviceNotAvailable` - The device associated with the stream is no longer available.
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## cpal::error::StreamError

*Enum*

Errors that might occur while a stream is running.

**Variants:**
- `DeviceNotAvailable` - The device no longer exists. This can happen if the device is disconnected while the
- `StreamInvalidated` - The stream configuration is no longer valid and must be rebuilt.
- `BufferUnderrun` - Buffer underrun or overrun occurred, causing a potential audio glitch.
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Error, Eq

**Trait Implementations:**

- **From**
  - `fn from(err: BackendSpecificError) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## cpal::error::SupportedStreamConfigsError

*Enum*

Error that can happen when enumerating the list of supported formats.

**Variants:**
- `DeviceNotAvailable` - The device no longer exists. This can happen if the device is disconnected while the
- `InvalidArgument` - We called something the C-Layer did not understand
- `BackendSpecific{ err: BackendSpecificError }` - See the [`BackendSpecificError`] docs for more information about this error variant.

**Traits:** Error, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(err: BackendSpecificError) -> Self`



