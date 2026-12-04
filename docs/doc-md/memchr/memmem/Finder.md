**memchr > memmem > Finder**

# Module: memmem::Finder

## Contents

**Functions**

- [`into_owned`](#into_owned) - Convert this finder into its owned variant, such that it no longer

---

## memchr::memmem::Finder::into_owned

*Function*

Convert this finder into its owned variant, such that it no longer
borrows the needle.

If this is already an owned finder, then this is a no-op. Otherwise,
this copies the needle.

This is only available when the `alloc` feature is enabled.

```rust
fn into_owned(self: Self) -> Finder<'static>
```



