**naga > front > wgsl**

# Module: front::wgsl

## Contents

**Structs**

- [`Frontend`](#frontend)

**Functions**

- [`parse_str`](#parse_str) - <div class="warning">

---

## naga::front::wgsl::Frontend

*Struct*

**Methods:**

- `fn new() -> Self`
- `fn new_with_options(options: Options) -> Self`
- `fn set_options(self: & mut Self, options: Options)`
- `fn parse(self: & mut Self, source: &str) -> core::result::Result<crate::Module, ParseError>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::front::wgsl::parse_str

*Function*

<div class="warning">

This function may consume a lot of stack space. Compiler-enforced limits for parsing recursion
exist; if shader compilation runs into them, it will return an error gracefully. However, on
some build profiles and platforms, the default stack size for a thread may be exceeded before
this limit is reached during parsing. Callers should ensure that there is enough stack space
for this, particularly if calls to this method are exposed to user input.

</div>

```rust
fn parse_str(source: &str) -> core::result::Result<crate::Module, ParseError>
```



