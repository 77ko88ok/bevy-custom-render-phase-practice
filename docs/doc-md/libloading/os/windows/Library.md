**libloading > os > windows > Library**

# Module: os::windows::Library

## Contents

**Functions**

- [`close`](#close) - Unload the library.
- [`get`](#get) - Get a pointer to a function or static variable by symbol name.
- [`load_with_flags`](#load_with_flags) - Find and load a module, additionally adjusting behaviour with flags.
- [`new`](#new) - Find and load a module.
- [`open_already_loaded`](#open_already_loaded) - Get a module that is already loaded by the program.
- [`this`](#this) - Get the `Library` representing the original program executable.

---

## libloading::os::windows::Library::close

*Function*

Unload the library.

You only need to call this if you are interested in handling any errors that may arise when
library is unloaded. Otherwise this will be done when `Library` is dropped.

The underlying data structures may still get leaked if an error does occur.

```rust
fn close(self: Self) -> Result<(), crate::Error>
```



## libloading::os::windows::Library::get

*Function*

Get a pointer to a function or static variable by symbol name.

The `symbol` may not contain any null bytes, with the exception of the last byte. A null
terminated `symbol` may avoid a string allocation in some cases.

Symbol is interpreted as-is; no mangling is done. This means that symbols like `x::y` are
most likely invalid.

# Safety

Users of this API must specify the correct type of the function or variable loaded.

```rust
fn get<T>(self: &Self, symbol: &[u8]) -> Result<Symbol<T>, crate::Error>
```



## libloading::os::windows::Library::load_with_flags

*Function*

Find and load a module, additionally adjusting behaviour with flags.

See [`Library::new`] for documentation on the handling of the `filename` argument. See the
[flag table on MSDN][flags] for information on applicable values for the `flags` argument.

Corresponds to `LoadLibraryExW(filename, reserved: NULL, flags)`.

[flags]: https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters

# Safety

When a library is loaded, initialisation routines contained within the library are executed.
For the purposes of safety, the execution of these routines is conceptually the same calling an
unknown foreign function and may impose arbitrary requirements on the caller for the call
to be sound.

Additionally, the callers of this function must also ensure that execution of the
termination routines contained within the library is safe as well. These routines may be
executed when the library is unloaded.

```rust
fn load_with_flags<P>(filename: P, flags: u32) -> Result<Library, crate::Error>
```



## libloading::os::windows::Library::new

*Function*

Find and load a module.

If the `filename` specifies a full path, the function only searches that path for the
module. Otherwise, if the `filename` specifies a relative path or a module name without a
path, the function uses a Windows-specific search strategy to find the module. For more
information, see the [Remarks on MSDN][msdn].

If the `filename` specifies a library filename without a path and with the extension omitted,
the `.dll` extension is implicitly added. This behaviour may be suppressed by appending a
trailing `.` to the `filename`.

This is equivalent to <code>[Library::load_with_flags](filename, 0)</code>.

[msdn]: https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryw#remarks

# Safety

When a library is loaded, initialisation routines contained within the library are executed.
For the purposes of safety, the execution of these routines is conceptually the same calling an
unknown foreign function and may impose arbitrary requirements on the caller for the call
to be sound.

Additionally, the callers of this function must also ensure that execution of the
termination routines contained within the library is safe as well. These routines may be
executed when the library is unloaded.

```rust
fn new<P>(filename: P) -> Result<Library, crate::Error>
```



## libloading::os::windows::Library::open_already_loaded

*Function*

Get a module that is already loaded by the program.

This function returns a `Library` corresponding to a module with the given name that is
already mapped into the address space of the process. If the module isn't found, an error is
returned.

If the `filename` does not include a full path and there are multiple different loaded
modules corresponding to the `filename`, it is impossible to predict which module handle
will be returned. For more information refer to [MSDN].

If the `filename` specifies a library filename without a path and with the extension omitted,
the `.dll` extension is implicitly added. This behaviour may be suppressed by appending a
trailing `.` to the `filename`.

This is equivalent to `GetModuleHandleExW(0, filename, _)`.

[MSDN]: https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-getmodulehandleexw

```rust
fn open_already_loaded<P>(filename: P) -> Result<Library, crate::Error>
```



## libloading::os::windows::Library::this

*Function*

Get the `Library` representing the original program executable.

Note that the behaviour of the `Library` loaded with this method is different from
Libraries loaded with [`os::unix::Library::this`]. For more information refer to [MSDN].

Corresponds to `GetModuleHandleExW(0, NULL, _)`.

[`os::unix::Library::this`]: crate::os::unix::Library::this
[MSDN]: https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-getmodulehandleexw

```rust
fn this() -> Result<Library, crate::Error>
```



