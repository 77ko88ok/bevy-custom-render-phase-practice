**libc > windows > msvc**

# Module: windows::msvc

## Contents

**Functions**

- [`memccpy`](#memccpy)
- [`stricmp`](#stricmp)
- [`strnicmp`](#strnicmp)

**Constants**

- [`EOTHER`](#eother)

---

## libc::windows::msvc::EOTHER

*Constant*: `c_int`



## libc::windows::msvc::memccpy

*Function*

```rust
fn memccpy(dest: *mut c_void, src: *const c_void, c: c_int, count: size_t) -> *mut c_void
```



## libc::windows::msvc::stricmp

*Function*

```rust
fn stricmp(s1: *const c_char, s2: *const c_char) -> c_int
```



## libc::windows::msvc::strnicmp

*Function*

```rust
fn strnicmp(s1: *const c_char, s2: *const c_char, n: size_t) -> c_int
```



