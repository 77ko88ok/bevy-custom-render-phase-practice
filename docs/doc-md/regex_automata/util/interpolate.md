**regex_automata > util > interpolate**

# Module: util::interpolate

## Contents

**Functions**

- [`bytes`](#bytes) - Accepts a replacement byte string and interpolates capture references with
- [`string`](#string) - Accepts a replacement string and interpolates capture references with their

---

## regex_automata::util::interpolate::bytes

*Function*

Accepts a replacement byte string and interpolates capture references with
their corresponding values.

`append` should be a function that appends the byte string value of a
capture group at a particular index to the byte string given. If the
capture group index is invalid, then nothing should be appended.

`name_to_index` should be a function that maps a capture group name to a
capture group index. If the given name doesn't exist, then `None` should
be returned.

Finally, `dst` is where the final interpolated contents should be written.
If `replacement` contains no capture group references, then `dst` will be
equivalent to `replacement`.

See the [module documentation](self) for details about the format
supported.

# Example

```
use regex_automata::util::interpolate;

let mut dst = vec![];
interpolate::bytes(
    b"foo $bar baz",
    |index, dst| {
        if index == 0 {
            dst.extend_from_slice(b"BAR");
        }
    },
    |name| {
        if name == "bar" {
            Some(0)
        } else {
            None
        }
    },
    &mut dst,
);
assert_eq!(&b"foo BAR baz"[..], dst);
```

```rust
fn bytes<impl FnMut(usize, &mut Vec<u8>), impl FnMut(&str) -> Option<usize>>(replacement: &[u8], append: impl Trait, name_to_index: impl Trait, dst: & mut alloc::vec::Vec<u8>)
```



## regex_automata::util::interpolate::string

*Function*

Accepts a replacement string and interpolates capture references with their
corresponding values.

`append` should be a function that appends the string value of a capture
group at a particular index to the string given. If the capture group
index is invalid, then nothing should be appended.

`name_to_index` should be a function that maps a capture group name to a
capture group index. If the given name doesn't exist, then `None` should
be returned.

Finally, `dst` is where the final interpolated contents should be written.
If `replacement` contains no capture group references, then `dst` will be
equivalent to `replacement`.

See the [module documentation](self) for details about the format
supported.

# Example

```
use regex_automata::util::interpolate;

let mut dst = String::new();
interpolate::string(
    "foo $bar baz",
    |index, dst| {
        if index == 0 {
            dst.push_str("BAR");
        }
    },
    |name| {
        if name == "bar" {
            Some(0)
        } else {
            None
        }
    },
    &mut dst,
);
assert_eq!("foo BAR baz", dst);
```

```rust
fn string<impl FnMut(usize, &mut String), impl FnMut(&str) -> Option<usize>>(replacement: &str, append: impl Trait, name_to_index: impl Trait, dst: & mut alloc::string::String)
```



