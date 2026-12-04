**getrandom > error > Error**

# Module: error::Error

## Contents

**Functions**

- [`raw_os_error`](#raw_os_error) - Extract the raw OS error code (if this error came from the OS)

---

## getrandom::error::Error::raw_os_error

*Function*

Extract the raw OS error code (if this error came from the OS)

This method is identical to [`std::io::Error::raw_os_error()`][1], except
that it works in `no_std` contexts. On most targets this method returns
`Option<i32>`, but some platforms (e.g. UEFI) may use a different primitive
type like `usize`. Consult with the [`RawOsError`] docs for more information.

If this method returns `None`, the error value can still be formatted via
the `Display` implementation.

[1]: https://doc.rust-lang.org/std/io/struct.Error.html#method.raw_os_error
[`RawOsError`]: https://doc.rust-lang.org/std/io/type.RawOsError.html

```rust
fn raw_os_error(self: Self) -> Option<RawOsError>
```



