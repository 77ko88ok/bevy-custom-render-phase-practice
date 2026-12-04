**wgsl_parse > error > Error**

# Module: error::Error

## Contents

**Functions**

- [`with_source`](#with_source) - Returns an [`ErrorWithSource`], a wrapper type that implements `Display` and prints

---

## wgsl_parse::error::Error::with_source

*Function*

Returns an [`ErrorWithSource`], a wrapper type that implements `Display` and prints
a user-friendly error snippet.

```rust
fn with_source(self: Self, source: Cow<str>) -> ErrorWithSource
```



