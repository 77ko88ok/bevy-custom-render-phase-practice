# windows_strings

## Windows string types

The [windows-strings](https://crates.io/crates/windows-strings) crate provides common Windows string types used by various Windows APIs.

* [Getting started](https://kennykerr.ca/rust-getting-started/)
* [Samples](https://github.com/microsoft/windows-rs/tree/master/crates/samples)
* [Releases](https://github.com/microsoft/windows-rs/releases)

Start by adding the following to your Cargo.toml file:

```toml
[dependencies.windows-strings]
version = "0.5"
```

Use the Windows string types as needed:

```rust
use windows_strings::*;

const A: PCSTR = s!("ansi");
const W: PCWSTR = w!("wide");

fn main() {
    let b = BSTR::from("bstr");
    let h = HSTRING::from("hstring");

    assert_eq!(b, "bstr");
    assert_eq!(h, "hstring");

    assert_eq!(unsafe { A.to_string().unwrap() }, "ansi");
    assert_eq!(unsafe { W.to_string().unwrap() }, "wide");
}
```

## Modules

### [`windows_strings`](windows_strings.md)

*3 macros*

### [`bstr`](bstr.md)

*1 struct*

### [`hstring`](hstring.md)

*1 struct*

### [`hstring_builder`](hstring_builder.md)

*1 struct*

### [`pcstr`](pcstr.md)

*1 struct*

### [`pcwstr`](pcwstr.md)

*1 struct*

### [`pstr`](pstr.md)

*1 struct*

### [`pwstr`](pwstr.md)

*1 struct*

