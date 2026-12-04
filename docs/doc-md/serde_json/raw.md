**serde_json > raw**

# Module: raw

## Contents

**Structs**

- [`RawValue`](#rawvalue) - Reference to a range of bytes encompassing a single valid JSON value in the

**Functions**

- [`to_raw_value`](#to_raw_value) - Convert a `T` into a boxed `RawValue`.

---

## serde_json::raw::RawValue

*Struct*

Reference to a range of bytes encompassing a single valid JSON value in the
input data.

A `RawValue` can be used to defer parsing parts of a payload until later,
or to avoid parsing it at all in the case that part of the payload just
needs to be transferred verbatim into a different output object.

When serializing, a value of this type will retain its original formatting
and will not be minified or pretty-printed.

# Note

`RawValue` is only available if serde\_json is built with the `"raw_value"`
feature.

```toml
[dependencies]
serde_json = { version = "1.0", features = ["raw_value"] }
```

# Example

```
use serde::{Deserialize, Serialize};
use serde_json::{Result, value::RawValue};

#[derive(Deserialize)]
struct Input<'a> {
    code: u32,
    #[serde(borrow)]
    payload: &'a RawValue,
}

#[derive(Serialize)]
struct Output<'a> {
    info: (u32, &'a RawValue),
}

// Efficiently rearrange JSON input containing separate "code" and "payload"
// keys into a single "info" key holding an array of code and payload.
//
// This could be done equivalently using serde_json::Value as the type for
// payload, but &RawValue will perform better because it does not require
// memory allocation. The correct range of bytes is borrowed from the input
// data and pasted verbatim into the output.
fn rearrange(input: &str) -> Result<String> {
    let input: Input = serde_json::from_str(input)?;

    let output = Output {
        info: (input.code, input.payload),
    };

    serde_json::to_string(&output)
}

fn main() -> Result<()> {
    let out = rearrange(r#" {"code": 200, "payload": {}} "#)?;

    assert_eq!(out, r#"{"info":[200,{}]}"#);

    Ok(())
}
```

# Ownership

The typical usage of `RawValue` will be in the borrowed form:

```
# use serde::Deserialize;
# use serde_json::value::RawValue;
#
#[derive(Deserialize)]
struct SomeStruct<'a> {
    #[serde(borrow)]
    raw_value: &'a RawValue,
}
```

The borrowed form is suitable when deserializing through
[`serde_json::from_str`] and [`serde_json::from_slice`] which support
borrowing from the input data without memory allocation.

When deserializing through [`serde_json::from_reader`] you will need to use
the boxed form of `RawValue` instead. This is almost as efficient but
involves buffering the raw value from the I/O stream into memory.

[`serde_json::from_str`]: crate::from_str
[`serde_json::from_slice`]: crate::from_slice
[`serde_json::from_reader`]: crate::from_reader

```
# use serde::Deserialize;
# use serde_json::value::RawValue;
#
#[derive(Deserialize)]
struct SomeStruct {
    raw_value: Box<RawValue>,
}
```

**Methods:**

- `fn from_string(json: String) -> Result<Box<Self>, Error>` - Convert an owned `String` of JSON data to an owned `RawValue`.
- `fn from_string_unchecked(json: String) -> Box<Self>` - Convert an owned `String` of JSON data to an owned `RawValue` without
- `fn get(self: &Self) -> &str` - Access the JSON text underlying a raw value.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, formatter: & mut fmt::Formatter) -> fmt::Result`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## serde_json::raw::to_raw_value

*Function*

Convert a `T` into a boxed `RawValue`.

# Example

```
// Upstream crate
# #[derive(Serialize)]
pub struct Thing {
    foo: String,
    bar: Option<String>,
    extra_data: Box<RawValue>,
}

// Local crate
use serde::Serialize;
use serde_json::value::{to_raw_value, RawValue};

#[derive(Serialize)]
struct MyExtraData {
    a: u32,
    b: u32,
}

let my_thing = Thing {
    foo: "FooVal".into(),
    bar: None,
    extra_data: to_raw_value(&MyExtraData { a: 1, b: 2 }).unwrap(),
};
# assert_eq!(
#     serde_json::to_value(my_thing).unwrap(),
#     serde_json::json!({
#         "foo": "FooVal",
#         "bar": null,
#         "extra_data": { "a": 1, "b": 2 }
#     })
# );
```

# Errors

This conversion can fail if `T`'s implementation of `Serialize` decides to
fail, or if `T` contains a map with non-string keys.

```
use std::collections::BTreeMap;

// The keys in this map are vectors, not strings.
let mut map = BTreeMap::new();
map.insert(vec![32, 64], "x86");

println!("{}", serde_json::value::to_raw_value(&map).unwrap_err());
```

```rust
fn to_raw_value<T>(value: &T) -> Result<alloc::boxed::Box<RawValue>, crate::error::Error>
```



