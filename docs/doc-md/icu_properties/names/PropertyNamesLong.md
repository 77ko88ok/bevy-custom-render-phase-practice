**icu_properties > names > PropertyNamesLong**

# Module: names::PropertyNamesLong

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Construct a borrowed version of this type that can be queried.
- [`new`](#new) - Creates a new instance of `PropertyNamesLongBorrowed<T>`.

---

## icu_properties::names::PropertyNamesLong::as_borrowed

*Function*

Construct a borrowed version of this type that can be queried.

This avoids a potential small underlying cost per API call (like `get_static()`) by consolidating it
up front.

```rust
fn as_borrowed(self: &Self) -> PropertyNamesLongBorrowed<T>
```



## icu_properties::names::PropertyNamesLong::new

*Function*

Creates a new instance of `PropertyNamesLongBorrowed<T>`.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new() -> PropertyNamesLongBorrowed<'static, T>
```



