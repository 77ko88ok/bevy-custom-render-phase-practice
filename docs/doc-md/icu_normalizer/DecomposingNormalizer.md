**icu_normalizer > DecomposingNormalizer**

# Module: DecomposingNormalizer

## Contents

**Functions**

- [`new_nfd`](#new_nfd) - NFD constructor using compiled data.
- [`new_nfkd`](#new_nfkd) - NFKD constructor using compiled data.

---

## icu_normalizer::DecomposingNormalizer::new_nfd

*Function*

NFD constructor using compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new_nfd() -> DecomposingNormalizerBorrowed<'static>
```



## icu_normalizer::DecomposingNormalizer::new_nfkd

*Function*

NFKD constructor using compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new_nfkd() -> DecomposingNormalizerBorrowed<'static>
```



