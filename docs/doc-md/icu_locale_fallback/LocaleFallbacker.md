**icu_locale_fallback > LocaleFallbacker**

# Module: LocaleFallbacker

## Contents

**Functions**

- [`new`](#new) - Creates a [`LocaleFallbacker`] with compiled fallback data (likely subtags and parent locales).

---

## icu_locale_fallback::LocaleFallbacker::new

*Function*

Creates a [`LocaleFallbacker`] with compiled fallback data (likely subtags and parent locales).

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new<'a>() -> LocaleFallbackerBorrowed<'a>
```



