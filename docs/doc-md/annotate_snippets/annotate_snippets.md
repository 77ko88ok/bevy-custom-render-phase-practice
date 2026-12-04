**annotate_snippets**

# Module: annotate_snippets

## Contents

**Modules**

- [`level`](#level) - [`Level`] constants for easy importing
- [`renderer`](#renderer) - The [Renderer] and its settings

**Functions**

- [`normalize_untrusted_str`](#normalize_untrusted_str) - Normalize the string to avoid any unicode control characters.

---

## Module: level

[`Level`] constants for easy importing



## annotate_snippets::normalize_untrusted_str

*Function*

Normalize the string to avoid any unicode control characters.

This is important for untrusted input, as it can contain
invalid unicode sequences.

```rust
fn normalize_untrusted_str(s: &str) -> alloc::string::String
```



## Module: renderer

The [Renderer] and its settings

# Example

```
# use annotate_snippets::*;
# use annotate_snippets::renderer::*;
# use annotate_snippets::Level;
let report = // ...
# &[Group::with_title(
#     Level::ERROR
#         .primary_title("unresolved import `baz::zed`")
#         .id("E0432")
# )];

let renderer = Renderer::styled().decor_style(DecorStyle::Unicode);
let output = renderer.render(report);
anstream::println!("{output}");
```



