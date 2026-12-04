**bevy_text > parley_context > FontCx**

# Module: parley_context::FontCx

## Contents

**Functions**

- [`get_family`](#get_family) - Get the family name associated with a [`FontSource`].

---

## bevy_text::parley_context::FontCx::get_family

*Function*

Get the family name associated with a [`FontSource`].

If the `FontSource` is a `Handle`, returns `None`. The family name can be found by using the handle to look
up the `Font` asset instead.

```rust
fn get_family<'a>(self: &'a  mut Self, source: &'a FontSource) -> Option<&'a str>
```



