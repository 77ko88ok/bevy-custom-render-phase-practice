**icu_properties > names > PropertyNamesShort**

# Module: names::PropertyNamesShort

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Construct a borrowed version of this type that can be queried.
- [`new`](#new) - Creates a new instance of `PropertyNamesShortBorrowed<T>`.

---

## icu_properties::names::PropertyNamesShort::as_borrowed

*Function*

Construct a borrowed version of this type that can be queried.

This avoids a potential small underlying cost per API call (like `get_static()`) by consolidating it
up front.

```rust
fn as_borrowed(self: &Self) -> PropertyNamesShortBorrowed<T>
```



## icu_properties::names::PropertyNamesShort::new

*Function*

Creates a new instance of `PropertyNamesShortBorrowed<T>`.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new() -> PropertyNamesShortBorrowed<'static, T>
```



