**libloading > os > windows**

# Module: os::windows

## Contents

**Structs**

- [`Library`](#library) - The platform-specific counterpart of the cross-platform [`Library`](crate::Library).
- [`Symbol`](#symbol) - A symbol from a library.

**Constants**

- [`LOAD_IGNORE_CODE_AUTHZ_LEVEL`](#load_ignore_code_authz_level) - Do not check AppLocker rules or apply Software Restriction Policies for the DLL.
- [`LOAD_LIBRARY_AS_DATAFILE`](#load_library_as_datafile) - Map the file into the calling process’ virtual address space as if it were a data file.
- [`LOAD_LIBRARY_AS_DATAFILE_EXCLUSIVE`](#load_library_as_datafile_exclusive) - Map the file into the calling process’ virtual address space as if it were a data file.
- [`LOAD_LIBRARY_AS_IMAGE_RESOURCE`](#load_library_as_image_resource) - Map the file into the process’ virtual address space as an image file.
- [`LOAD_LIBRARY_REQUIRE_SIGNED_TARGET`](#load_library_require_signed_target) - Specifies that the digital signature of the binary image must be checked at load time.
- [`LOAD_LIBRARY_SAFE_CURRENT_DIRS`](#load_library_safe_current_dirs) - Allow loading a DLL for execution from the current directory only if it is under a directory in
- [`LOAD_LIBRARY_SEARCH_APPLICATION_DIR`](#load_library_search_application_dir) - Search the application's installation directory for the DLL and its dependencies.
- [`LOAD_LIBRARY_SEARCH_DEFAULT_DIRS`](#load_library_search_default_dirs) - Search default directories when looking for the DLL and its dependencies.
- [`LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR`](#load_library_search_dll_load_dir) - Directory that contains the DLL is temporarily added to the beginning of the list of
- [`LOAD_LIBRARY_SEARCH_SYSTEM32`](#load_library_search_system32) - Search `%windows%\system32` for the DLL and its dependencies.
- [`LOAD_LIBRARY_SEARCH_USER_DIRS`](#load_library_search_user_dirs) -  Directories added using the `AddDllDirectory` or the `SetDllDirectory` function are searched
- [`LOAD_WITH_ALTERED_SEARCH_PATH`](#load_with_altered_search_path) - If `filename` specifies an absolute path, the system uses the alternate file search strategy

---

## libloading::os::windows::LOAD_IGNORE_CODE_AUTHZ_LEVEL

*Constant*: `u32`

Do not check AppLocker rules or apply Software Restriction Policies for the DLL.

This action applies only to the DLL being loaded and not to its dependencies. This value is
recommended for use in setup programs that must run extracted DLLs during installation.

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_AS_DATAFILE

*Constant*: `u32`

Map the file into the calling process’ virtual address space as if it were a data file.

Nothing is done to execute or prepare to execute the mapped file. Therefore, you cannot call
functions like [`Library::get`] with this DLL. Using this value causes writes to read-only
memory to raise an access violation. Use this flag when you want to load a DLL only to extract
messages or resources from it.

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_AS_DATAFILE_EXCLUSIVE

*Constant*: `u32`

Map the file into the calling process’ virtual address space as if it were a data file.

Similar to [`LOAD_LIBRARY_AS_DATAFILE`], except that the DLL file is opened with exclusive
write access for the calling process. Other processes cannot open the DLL file for write access
while it is in use. However, the DLL can still be opened by other processes.

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_AS_IMAGE_RESOURCE

*Constant*: `u32`

Map the file into the process’ virtual address space as an image file.

The loader does not load the static imports or perform the other usual initialisation steps.
Use this flag when you want to load a DLL only to extract messages or resources from it.

Unless the application depends on the file having the in-memory layout of an image, this value
should be used with either [`LOAD_LIBRARY_AS_DATAFILE_EXCLUSIVE`] or
[`LOAD_LIBRARY_AS_DATAFILE`].

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_REQUIRE_SIGNED_TARGET

*Constant*: `u32`

Specifies that the digital signature of the binary image must be checked at load time.

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_SAFE_CURRENT_DIRS

*Constant*: `u32`

Allow loading a DLL for execution from the current directory only if it is under a directory in
the Safe load list.

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_SEARCH_APPLICATION_DIR

*Constant*: `u32`

Search the application's installation directory for the DLL and its dependencies.

Directories in the standard search path are not searched. This value cannot be combined with
[`LOAD_WITH_ALTERED_SEARCH_PATH`].

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_SEARCH_DEFAULT_DIRS

*Constant*: `u32`

Search default directories when looking for the DLL and its dependencies.

This value is a combination of [`LOAD_LIBRARY_SEARCH_APPLICATION_DIR`],
[`LOAD_LIBRARY_SEARCH_SYSTEM32`], and [`LOAD_LIBRARY_SEARCH_USER_DIRS`]. Directories in the
standard search path are not searched. This value cannot be combined with
[`LOAD_WITH_ALTERED_SEARCH_PATH`].

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR

*Constant*: `u32`

Directory that contains the DLL is temporarily added to the beginning of the list of
directories that are searched for the DLL’s dependencies.

Directories in the standard search path are not searched.

The `filename` parameter must specify a fully qualified path. This value cannot be combined
with [`LOAD_WITH_ALTERED_SEARCH_PATH`].

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_SEARCH_SYSTEM32

*Constant*: `u32`

Search `%windows%\system32` for the DLL and its dependencies.

Directories in the standard search path are not searched. This value cannot be combined with
[`LOAD_WITH_ALTERED_SEARCH_PATH`].

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_LIBRARY_SEARCH_USER_DIRS

*Constant*: `u32`

 Directories added using the `AddDllDirectory` or the `SetDllDirectory` function are searched
 for the DLL and its dependencies.

 If more than one directory has been added, the order in which the directories are searched is
 unspecified. Directories in the standard search path are not searched. This value cannot be
 combined with [`LOAD_WITH_ALTERED_SEARCH_PATH`].

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).



## libloading::os::windows::LOAD_WITH_ALTERED_SEARCH_PATH

*Constant*: `u32`

If `filename` specifies an absolute path, the system uses the alternate file search strategy
discussed in the [Remarks section] to find associated executable modules that the specified
module causes to be loaded.

If this value is used and `filename` specifies a relative path, the behaviour is undefined.

If this value is not used, or if `filename` does not specify a path, the system uses the
standard search strategy discussed in the [Remarks section] to find associated executable
modules that the specified module causes to be loaded.

See [flag documentation on MSDN](https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#parameters).

[Remarks]: https://docs.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw#remarks



## libloading::os::windows::Library

*Struct*

The platform-specific counterpart of the cross-platform [`Library`](crate::Library).

**Tuple Struct**: `()`

**Methods:**

- `fn new<P>(filename: P) -> Result<Library, crate::Error>` - Find and load a module.
- `fn this() -> Result<Library, crate::Error>` - Get the `Library` representing the original program executable.
- `fn open_already_loaded<P>(filename: P) -> Result<Library, crate::Error>` - Get a module that is already loaded by the program.
- `fn load_with_flags<P>(filename: P, flags: u32) -> Result<Library, crate::Error>` - Find and load a module, additionally adjusting behaviour with flags.
- `fn pin(self: &Self) -> Result<(), crate::Error>` - Attempts to pin the module represented by the current `Library` into memory.
- `fn get<T>(self: &Self, symbol: &[u8]) -> Result<Symbol<T>, crate::Error>` - Get a pointer to a function or static variable by symbol name.
- `fn get_ordinal<T>(self: &Self, ordinal: u16) -> Result<Symbol<T>, crate::Error>` - Get a pointer to a function or static variable by ordinal number.
- `fn into_raw(self: Self) -> isize` - Convert the `Library` to a raw handle.
- `fn from_raw(handle: isize) -> Library` - Convert a raw handle to a `Library`.
- `fn close(self: Self) -> Result<(), crate::Error>` - Unload the library.

**Traits:** Sync, Send

**Trait Implementations:**

- **From**
  - `fn from(lib: Library) -> imp::Library`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## libloading::os::windows::Symbol

*Struct*

A symbol from a library.

A major difference compared to the cross-platform `Symbol` is that this does not ensure that the
`Symbol` does not outlive the `Library` that it comes from.

**Generic Parameters:**
- T

**Methods:**

- `fn lift_option(self: Self) -> Option<Symbol<T>>` - Lift Option out of the symbol.
- `fn into_raw(self: Self) -> Option<fn(...)>` - Convert the loaded `Symbol` into a handle.
- `fn as_raw_ptr(self: Self) -> *mut raw::c_void` - Convert the loaded `Symbol` into a raw pointer.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Clone**
  - `fn clone(self: &Self) -> Symbol<T>`



