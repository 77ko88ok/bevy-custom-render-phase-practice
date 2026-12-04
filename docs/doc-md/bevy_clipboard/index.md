# bevy_clipboard

This crate provides a platform-agnostic interface for accessing the clipboard.

Read (and write) to the [`Clipboard`] resource to interact with the system clipboard.

Note that this crate is deliberately low-level with minimal dependencies:
it does not provide any input integration for clipboard operations,
such as Ctrl+C/Ctrl+V support.

This should be provided by other crates (or your own systems) which depend on `bevy_clipboard`,
such as `bevy_ui_widgets` in the case of text editing.

`bevy_clipboard`'s primary advantage over using [`arboard`](https://crates.io/crates/arboard) directly is that
it provides a consistent API across all platforms, with a simple but robust fallback when `arboard`
is not available or clipboard permissions are not granted.

## Platform support

On Android and iOS, `arboard` is not available and the `system_clipboard` feature has no
effect. The [`Clipboard`] resource still works, but reads and writes go to an in-process
buffer that is invisible to other applications and does not survive process exit.

On Windows and Unix, clipboard operations are performed synchronously and results are
available immediately. On wasm32, results are accessed via [`ClipboardRead`], which can
be polled for completion.

Images are supported on Windows and Unix when the `image` feature is enabled, which depends on `system_clipboard`.
Image support is not available on wasm32, Android, or iOS.

## Modules

### [`bevy_clipboard`](bevy_clipboard.md)

*1 module, 2 enums, 2 structs*

### [`Clipboard`](Clipboard.md)

*2 functions*

### [`ClipboardRead`](ClipboardRead.md)

*1 function*

