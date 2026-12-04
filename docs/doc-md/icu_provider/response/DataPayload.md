**icu_provider > response > DataPayload**

# Module: response::DataPayload

## Contents

**Functions**

- [`cast`](#cast) - Convert between two [`DynamicDataMarker`] types that are compatible with each other
- [`dynamic_cast_mut`](#dynamic_cast_mut) - Convert a mutable reference of a [`DataPayload`] to another mutable reference
- [`from_static_ref`](#from_static_ref) - Construct a [`DataPayload`] from a static reference.
- [`from_yoked_buffer`](#from_yoked_buffer) - Converts a yoked byte buffer into a `DataPayload<BufferMarker>`.
- [`get`](#get) - Borrows the underlying data.
- [`map_project`](#map_project) - Maps `DataPayload<M>` to `DataPayload<M2>` by projecting it with [`Yoke::map_project`].
- [`map_project_cloned`](#map_project_cloned) - Version of [`DataPayload::map_project()`] that borrows `self` instead of moving `self`.
- [`try_map_project`](#try_map_project) - Version of [`DataPayload::map_project()`] that bubbles up an error from `f`.
- [`try_map_project_cloned`](#try_map_project_cloned) - Version of [`DataPayload::map_project_cloned()`] that  bubbles up an error from `f`.
- [`with_mut`](#with_mut) - Mutate the data contained in this [`DataPayload`].

---

## icu_provider::response::DataPayload::cast

*Function*

Convert between two [`DynamicDataMarker`] types that are compatible with each other
with compile-time type checking.

This happens if they both have the same [`DynamicDataMarker::DataStruct`] type.

Can be used to erase the marker of a data payload in cases where multiple markers correspond
to the same data struct.

For runtime dynamic casting, use [`DataPayload::dynamic_cast_mut()`].

# Examples

```no_run
use icu_provider::hello_world::*;
use icu_provider::prelude::*;

struct CustomHelloWorldV1;
impl DynamicDataMarker for CustomHelloWorldV1 {
    type DataStruct = HelloWorld<'static>;
}

let hello_world: DataPayload<HelloWorldV1> = todo!();
let custom: DataPayload<CustomHelloWorldV1> = hello_world.cast();
```

```rust
fn cast<M2>(self: Self) -> DataPayload<M2>
```



## icu_provider::response::DataPayload::dynamic_cast_mut

*Function*

Convert a mutable reference of a [`DataPayload`] to another mutable reference
of the same type with runtime type checking.

Primarily useful to convert from a generic to a concrete marker type.

If the `M2` type argument does not match the true marker type, a `DataError` is returned.

For compile-time static casting, use [`DataPayload::cast()`].

# Examples

Change the results of a particular request based on marker:

```
use icu_locale_core::locale;
use icu_provider::hello_world::*;
use icu_provider::prelude::*;

struct MyWrapper<P> {
    inner: P,
}

impl<M, P> DataProvider<M> for MyWrapper<P>
where
    M: DataMarker,
    P: DataProvider<M>,
{
    #[inline]
    fn load(&self, req: DataRequest) -> Result<DataResponse<M>, DataError> {
        let mut res = self.inner.load(req)?;
        let mut cast_result =
            res.payload.dynamic_cast_mut::<HelloWorldV1>();
        if let Ok(ref mut concrete_payload) = cast_result {
            // Add an emoji to the hello world message
            concrete_payload.with_mut(|data| {
                data.message.to_mut().insert_str(0, "✨ ");
            });
        }
        Ok(res)
    }
}

let provider = MyWrapper {
    inner: HelloWorldProvider,
};
let formatter =
    HelloWorldFormatter::try_new_unstable(&provider, locale!("de").into())
        .unwrap();

assert_eq!(formatter.format_to_string(), "✨ Hallo Welt");
```

```rust
fn dynamic_cast_mut<M2>(self: & mut Self) -> Result<& mut DataPayload<M2>, DataError>
```



## icu_provider::response::DataPayload::from_static_ref

*Function*

Construct a [`DataPayload`] from a static reference.

This is mainly used by databake.

```rust
fn from_static_ref(data: &'static <M as >::DataStruct) -> Self
```



## icu_provider::response::DataPayload::from_yoked_buffer

*Function*

Converts a yoked byte buffer into a `DataPayload<BufferMarker>`.

```rust
fn from_yoked_buffer(yoke: Yoke<&'static [u8], Option<Cart>>) -> Self
```



## icu_provider::response::DataPayload::get

*Function*

Borrows the underlying data.

This function should be used like [`Deref`] would normally be used. For more information on
why [`DataPayload`] cannot implement [`Deref`], see the `yoke` crate.

# Examples

```
use icu_provider::hello_world::HelloWorldV1;
use icu_provider::prelude::*;

let payload = DataPayload::<HelloWorldV1>::from_static_str("Demo");

assert_eq!("Demo", payload.get().message);
```

```rust
fn get<'a>(self: &'a Self) -> &'a <<M as >::DataStruct as Yokeable>::Output
```



## icu_provider::response::DataPayload::map_project

*Function*

Maps `DataPayload<M>` to `DataPayload<M2>` by projecting it with [`Yoke::map_project`].

This is accomplished by a function that takes `M`'s data type and returns `M2`'s data
type. The function takes a second argument which should be ignored. For more details,
see [`Yoke::map_project()`].

The standard [`DataPayload::map_project()`] function moves `self` and cannot capture any
data from its context. Use one of the sister methods if you need these capabilities:

- [`DataPayload::map_project_cloned()`] if you don't have ownership of `self`
- [`DataPayload::try_map_project()`] to bubble up an error
- [`DataPayload::try_map_project_cloned()`] to do both of the above

# Examples

Map from `HelloWorld` to a `Cow<str>` containing just the message:

```
use icu_provider::hello_world::*;
use icu_provider::prelude::*;
use std::borrow::Cow;

// A custom marker type is required when using `map_project`. The DataStruct should be the
// target type, and the Cart should correspond to the type being transformed.

struct HelloWorldV1MessageMarker;
impl DynamicDataMarker for HelloWorldV1MessageMarker {
    type DataStruct = Cow<'static, str>;
}

let p1: DataPayload<HelloWorldV1> = DataPayload::from_owned(HelloWorld {
    message: Cow::Borrowed("Hello World"),
});

assert_eq!("Hello World", p1.get().message);

let p2: DataPayload<HelloWorldV1MessageMarker> = p1.map_project(|obj, _| obj.message);

// Note: at this point, p1 has been moved.
assert_eq!("Hello World", p2.get());
```

```rust
fn map_project<M2, F>(self: Self, f: F) -> DataPayload<M2>
```



## icu_provider::response::DataPayload::map_project_cloned

*Function*

Version of [`DataPayload::map_project()`] that borrows `self` instead of moving `self`.

# Examples

Same example as above, but this time, do not move out of `p1`:

```
// Same imports and definitions as above
# use icu_provider::hello_world::*;
# use icu_provider::prelude::*;
# use std::borrow::Cow;
# struct HelloWorldV1MessageMarker;
# impl DynamicDataMarker for HelloWorldV1MessageMarker {
#     type DataStruct = Cow<'static, str>;
# }

let p1: DataPayload<HelloWorldV1> = DataPayload::from_owned(HelloWorld {
    message: Cow::Borrowed("Hello World"),
});

assert_eq!("Hello World", p1.get().message);

let p2: DataPayload<HelloWorldV1MessageMarker> =
    p1.map_project_cloned(|obj, _| obj.message.clone());

// Note: p1 is still valid.
assert_eq!(p1.get().message, *p2.get());
```

```rust
fn map_project_cloned<'this, M2, F>(self: &'this Self, f: F) -> DataPayload<M2>
```



## icu_provider::response::DataPayload::try_map_project

*Function*

Version of [`DataPayload::map_project()`] that bubbles up an error from `f`.

# Examples

Same example as above, but bubble up an error:

```
// Same imports and definitions as above
# use icu_provider::hello_world::*;
# use icu_provider::prelude::*;
# use std::borrow::Cow;
# struct HelloWorldV1MessageMarker;
# impl DynamicDataMarker for HelloWorldV1MessageMarker {
#     type DataStruct = Cow<'static, str>;
# }

let p1: DataPayload<HelloWorldV1> = DataPayload::from_owned(HelloWorld {
    message: Cow::Borrowed("Hello World"),
});

assert_eq!("Hello World", p1.get().message);

let string_to_append = "Extra";
let p2: DataPayload<HelloWorldV1MessageMarker> =
    p1.try_map_project(|mut obj, _| {
        if obj.message.is_empty() {
            return Err("Example error");
        }
        obj.message.to_mut().push_str(string_to_append);
        Ok(obj.message)
    })?;

assert_eq!("Hello WorldExtra", p2.get());
# Ok::<(), &'static str>(())
```

```rust
fn try_map_project<M2, F, E>(self: Self, f: F) -> Result<DataPayload<M2>, E>
```



## icu_provider::response::DataPayload::try_map_project_cloned

*Function*

Version of [`DataPayload::map_project_cloned()`] that  bubbles up an error from `f`.

# Examples

Same example as above, but bubble up an error:

```
// Same imports and definitions as above
# use icu_provider::hello_world::*;
# use icu_provider::prelude::*;
# use std::borrow::Cow;
# struct HelloWorldV1MessageMarker;
# impl DynamicDataMarker for HelloWorldV1MessageMarker {
#     type DataStruct = Cow<'static, str>;
# }

let p1: DataPayload<HelloWorldV1> = DataPayload::from_owned(HelloWorld {
    message: Cow::Borrowed("Hello World"),
});

assert_eq!("Hello World", p1.get().message);

let string_to_append = "Extra";
let p2: DataPayload<HelloWorldV1MessageMarker> = p1
    .try_map_project_cloned(|obj, _| {
        if obj.message.is_empty() {
            return Err("Example error");
        }
        let mut message = obj.message.clone();
        message.to_mut().push_str(string_to_append);
        Ok(message)
    })?;

// Note: p1 is still valid, but the values no longer equal.
assert_ne!(p1.get().message, *p2.get());
assert_eq!("Hello WorldExtra", p2.get());
# Ok::<(), &'static str>(())
```

```rust
fn try_map_project_cloned<'this, M2, F, E>(self: &'this Self, f: F) -> Result<DataPayload<M2>, E>
```



## icu_provider::response::DataPayload::with_mut

*Function*

Mutate the data contained in this [`DataPayload`].

For safety, all mutation operations must take place within a helper function that cannot
borrow data from the surrounding context.

# Examples

Basic usage:

```
use icu_provider::hello_world::HelloWorldV1;
use icu_provider::prelude::*;

let mut payload = DataPayload::<HelloWorldV1>::from_static_str("Hello");

payload.with_mut(|s| s.message.to_mut().push_str(" World"));

assert_eq!("Hello World", payload.get().message);
```

To transfer data from the context into the data struct, use the `move` keyword:

```
use icu_provider::hello_world::HelloWorldV1;
use icu_provider::prelude::*;

let mut payload = DataPayload::<HelloWorldV1>::from_static_str("Hello");

let suffix = " World";
payload.with_mut(move |s| s.message.to_mut().push_str(suffix));

assert_eq!("Hello World", payload.get().message);
```

```rust
fn with_mut<'a, F>(self: &'a  mut Self, f: F)
```



