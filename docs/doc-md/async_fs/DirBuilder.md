**async_fs > DirBuilder**

# Module: DirBuilder

## Contents

**Functions**

- [`recursive`](#recursive) - Sets the option for recursive mode.

---

## async_fs::DirBuilder::recursive

*Function*

Sets the option for recursive mode.

When set to `true`, this option means all parent directories should be created recursively
if they don't exist. Parents are created with the same permissions as the final directory.

This option is initially set to `false`.

# Examples

```
use async_fs::DirBuilder;

let mut builder = DirBuilder::new();
builder.recursive(true);
```

```rust
fn recursive(self: & mut Self, recursive: bool) -> & mut Self
```



