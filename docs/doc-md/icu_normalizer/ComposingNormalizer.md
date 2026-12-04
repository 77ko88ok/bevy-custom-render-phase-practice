**icu_normalizer > ComposingNormalizer**

# Module: ComposingNormalizer

## Contents

**Functions**

- [`new_nfc`](#new_nfc) - NFC constructor using compiled data.
- [`new_nfkc`](#new_nfkc) - NFKC constructor using compiled data.

---

## icu_normalizer::ComposingNormalizer::new_nfc

*Function*

NFC constructor using compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new_nfc() -> ComposingNormalizerBorrowed<'static>
```



## icu_normalizer::ComposingNormalizer::new_nfkc

*Function*

NFKC constructor using compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new_nfkc() -> ComposingNormalizerBorrowed<'static>
```



