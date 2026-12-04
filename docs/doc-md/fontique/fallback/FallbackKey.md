**fontique > fallback > FallbackKey**

# Module: fallback::FallbackKey

## Contents

**Functions**

- [`locale`](#locale) - Returns a normalized version of the requested locale.
- [`new`](#new) - Creates a new fallback key from the given script and locale.

---

## fontique::fallback::FallbackKey::locale

*Function*

Returns a normalized version of the requested locale.

```rust
fn locale(self: &Self) -> Option<Language>
```



## fontique::fallback::FallbackKey::new

*Function*

Creates a new fallback key from the given script and locale.

```rust
fn new<impl Into<Script>>(script: impl Trait, locale: Option<&Language>) -> Self
```



