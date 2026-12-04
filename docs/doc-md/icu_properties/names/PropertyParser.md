**icu_properties > names > PropertyParser**

# Module: names::PropertyParser

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Construct a borrowed version of this type that can be queried.
- [`new`](#new) - Creates a new instance of `PropertyParser<T>` using compiled data.

---

## icu_properties::names::PropertyParser::as_borrowed

*Function*

Construct a borrowed version of this type that can be queried.

This avoids a potential small underlying cost per API call (like `get_strict()`) by consolidating it
up front.

```rust
fn as_borrowed(self: &Self) -> PropertyParserBorrowed<T>
```



## icu_properties::names::PropertyParser::new

*Function*

Creates a new instance of `PropertyParser<T>` using compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new() -> PropertyParserBorrowed<'static, T>
```



