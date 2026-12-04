**icu_properties > script > ScriptWithExtensions**

# Module: script::ScriptWithExtensions

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Construct a borrowed version of this type that can be queried.
- [`new`](#new) - Creates a new instance of `ScriptWithExtensionsBorrowed` using compiled data.

---

## icu_properties::script::ScriptWithExtensions::as_borrowed

*Function*

Construct a borrowed version of this type that can be queried.

This avoids a potential small underlying cost per API call (ex: `contains()`) by consolidating it
up front.

```rust
fn as_borrowed(self: &Self) -> ScriptWithExtensionsBorrowed
```



## icu_properties::script::ScriptWithExtensions::new

*Function*

Creates a new instance of `ScriptWithExtensionsBorrowed` using compiled data.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new() -> ScriptWithExtensionsBorrowed<'static>
```



