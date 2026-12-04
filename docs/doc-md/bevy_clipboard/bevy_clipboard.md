**bevy_clipboard**

# Module: bevy_clipboard

## Contents

**Modules**

- [`prelude`](#prelude) - Commonly used types and traits from `bevy_clipboard`.

**Structs**

- [`Clipboard`](#clipboard) - A resource which provides access to the system clipboard.
- [`ClipboardPlugin`](#clipboardplugin) - Adds clipboard support to a Bevy app.

**Enums**

- [`ClipboardError`](#clipboarderror) - An error that might happen during a clipboard operation.
- [`ClipboardRead`](#clipboardread) - Represents an attempt to read from the clipboard.

---

## bevy_clipboard::Clipboard

*Struct*

A resource which provides access to the system clipboard.

Use [`Clipboard::fetch_text`] to read text from the clipboard,
and [`Clipboard::set_text`] to write text to the clipboard.

## Warning: `system_clipboard` support is off-by-default

When the `system_clipboard` feature is disabled, operations read from and write to
an in-process [`String`] buffer rather than the clipboard provided by the operating system.
This means that you will not be able to copy and paste between your application and other applications,
and clipboard contents will not persist after your application exits.
This is a secure-by-default setup, but is not correct for many applications which require clipboard functionality.

The fallback is intended to allow clipboard functionality on platforms where `arboard` is not available (e.g. Android, iOS),
and to allow applications to have basic clipboard-like functionality without requiring enhanced permissions.

## Warning: multithreading deadlock risks

As the [`arboard`] documentation [warns](https://docs.rs/arboard/latest/arboard/struct.Clipboard.html#windows),
accessing the system clipboard on Windows can cause deadlocks if multiple threads or processes attempt to access it simultaneously.
Typical usage of the [`Clipboard`] resource should not encounter this issue: Bevy's copy of the [`Clipboard`] resource is unique,
and both reading from and writing to it requires exclusive access, enforced by Rust's borrowing rules.

However, care should be taken to avoid cloning the [`Clipboard`] resource, duplicating it between worlds, reading from it in parallel,
or otherwise sharing it across threads, as this could lead to multiple instances attempting to access the clipboard simultaneously and causing a deadlock.

**Methods:**

- `fn fetch_text(self: & mut Self) -> ClipboardRead` - Fetches UTF-8 text from the clipboard and returns it via a `ClipboardRead`.
- `fn set_text<'a, T>(self: & mut Self, text: T) -> Result<(), ClipboardError>` - Places the text onto the clipboard. Any valid UTF-8 string is accepted.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_clipboard::ClipboardError

*Enum*

An error that might happen during a clipboard operation.

**Variants:**
- `ContentNotAvailable` - Clipboard contents were unavailable or not in the expected format.
- `ClipboardNotSupported` - No suitable clipboard backend was available
- `ClipboardOccupied` - Clipboard access is temporarily locked by another process or thread.
- `ConversionFailure` - The data could not be converted to or from the required format.
- `Unknown{ description: String }` - An unknown error

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_clipboard::ClipboardPlugin

*Struct*

Adds clipboard support to a Bevy app.

The [`Clipboard`] resource is your main entry point.

See the [crate docs](crate) for more details.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut bevy_app::App)`
- **Default**
  - `fn default() -> Self`



## bevy_clipboard::ClipboardRead

*Enum*

Represents an attempt to read from the clipboard.

On desktop targets the result is available immediately.
On web, the result is fetched asynchronously.

The generic `T` parameter represents the type of clipboard content that we are attempting to read,
which is `String` by default for text reads.
If the clipboard contents do not match this type,
the read will fail with a [`ClipboardError::ContentNotAvailable`]
or [`ClipboardError::ConversionFailure`] error.

## Note on cloning

[`Clone`] on a [`ClipboardRead::Pending`] shares the underlying in-flight read, since
the inner state is held in an [`Arc`].
Only the first of the clones to successfully [`poll_result`](ClipboardRead::poll_result) will observe the value;
subsequent pollers will see `None` as if the read were still pending.

**Generic Parameters:**
- T

**Variants:**
- `Ready(Result<T, ClipboardError>)` - The clipboard contents are ready to be accessed.
- `Pending(alloc::sync::Arc<bevy_platform::sync::Mutex<Option<Result<T, ClipboardError>>>>)` - The clipboard contents are being fetched asynchronously.
- `Taken` - The clipboard contents have already been taken by a previous call to [`ClipboardRead::poll_result`].

**Methods:**

- `fn poll_result(self: & mut Self) -> Option<Result<T, ClipboardError>>` - The result of an attempt to read from the clipboard, once ready.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: prelude

Commonly used types and traits from `bevy_clipboard`.



