**libloading**

# Module: libloading

## Contents

**Modules**

- [`changelog`](#changelog) - The change log.
- [`os`](#os) - Unsafe but flexible platform-specific bindings to dynamic library loading facilities.

**Functions**

- [`library_filename`](#library_filename) - Converts a library name to a filename generally appropriate for use on the system.

---

## Module: changelog

The change log.



## libloading::library_filename

*Function*

Converts a library name to a filename generally appropriate for use on the system.

This function will prepend prefixes (such as `lib`) and suffixes (such as `.so`) to the library
`name` to construct the filename.

# Examples

It can be used to load global libraries in a platform independent manner:

```
use libloading::{Library, library_filename};
// Will attempt to load `libLLVM.so` on Linux, `libLLVM.dylib` on macOS and `LLVM.dll` on
// Windows.
let library = unsafe {
    Library::new(library_filename("LLVM"))
};
```

```rust
fn library_filename<S>(name: S) -> std::ffi::OsString
```



## Module: os

Unsafe but flexible platform-specific bindings to dynamic library loading facilities.

These modules expose more extensive and powerful bindings to the dynamic
library loading facilities. Use of these bindings come at the cost of less (in most cases,
none at all) safety guarantees, which are provided by the top-level bindings.

# Examples

Using these modules will likely involve conditional compilation:

```ignore
# extern crate libloading;
#[cfg(unix)]
use libloading::os::unix::*;
#[cfg(windows)]
use libloading::os::windows::*;
```



