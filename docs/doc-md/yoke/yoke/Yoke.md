**yoke > yoke > Yoke**

# Module: yoke::Yoke

## Contents

**Functions**

- [`attach_to_cart`](#attach_to_cart) - Construct a [`Yoke`] by yokeing an object to a cart in a closure.
- [`attach_to_cart_badly`](#attach_to_cart_badly) - Use [`Yoke::attach_to_cart()`].
- [`backing_cart`](#backing_cart) - Get a reference to the backing cart.
- [`convert_cart_into_option_pointer`](#convert_cart_into_option_pointer) - Converts a `Yoke<Y, Option<C>>` to `Yoke<Y, CartableOptionPointer<C>>`
- [`erase_arc_cart`](#erase_arc_cart) - Allows type-erasing the cart in a `Yoke<Y, Arc<C>>`.
- [`erase_box_cart`](#erase_box_cart) - Allows type-erasing the cart in a `Yoke<Y, Box<C>>`.
- [`erase_rc_cart`](#erase_rc_cart) - Allows type-erasing the cart in a `Yoke<Y, Rc<C>>`.
- [`get`](#get) - Obtain a valid reference to the yokeable data
- [`into_backing_cart`](#into_backing_cart) - Get the backing cart by value, dropping the yokeable object.
- [`map_project`](#map_project) - Allows one to "project" a yoke to perform a transformation on the data, potentially
- [`map_project_cloned`](#map_project_cloned) - This is similar to [`Yoke::map_project`], however it does not move
- [`map_with_cart`](#map_with_cart) - Allows one to produce a new yoke from both the cart and the old yoke. This will move the
- [`new_always_owned`](#new_always_owned) - Construct a new [`Yoke`] from static data. There will be no
- [`new_owned`](#new_owned) - Construct a new [`Yoke`] from static data. There will be no
- [`try_attach_to_cart`](#try_attach_to_cart) - Construct a [`Yoke`] by yokeing an object to a cart. If an error occurs in the
- [`try_attach_to_cart_badly`](#try_attach_to_cart_badly) - Use [`Yoke::try_attach_to_cart()`].
- [`try_map_project`](#try_map_project) - This is similar to [`Yoke::map_project`], however it can also bubble up an error
- [`try_map_project_cloned`](#try_map_project_cloned) - This is similar to [`Yoke::try_map_project`], however it does not move
- [`try_map_with_cart`](#try_map_with_cart) - This is similar to [`Yoke::map_with_cart`], but it can also bubble up an error
- [`with_mut`](#with_mut) - Mutate the stored [`Yokeable`] data.
- [`with_mut_return`](#with_mut_return) - Mutate the stored [`Yokeable`] data, and return `'static` data (possibly just `()`).
- [`wrap_cart_in_arc`](#wrap_cart_in_arc) - Helper function allowing one to wrap the cart type `C` in an `Arc<T>`.
- [`wrap_cart_in_box`](#wrap_cart_in_box) - Helper function allowing one to wrap the cart type `C` in a `Box<T>`.
- [`wrap_cart_in_either_a`](#wrap_cart_in_either_a) - Helper function allowing one to wrap the cart type `C` in an [`EitherCart`].
- [`wrap_cart_in_either_b`](#wrap_cart_in_either_b) - Helper function allowing one to wrap the cart type `C` in an [`EitherCart`].
- [`wrap_cart_in_rc`](#wrap_cart_in_rc) - Helper function allowing one to wrap the cart type `C` in an `Rc<T>`.

---

## yoke::yoke::Yoke::attach_to_cart

*Function*

Construct a [`Yoke`] by yokeing an object to a cart in a closure.

The closure can read and write data outside of its scope, but data it returns
may borrow only from the argument passed to the closure.

See also [`Yoke::try_attach_to_cart()`] to return a `Result` from the closure.

Call sites for this function may not compile pre-1.61; if this still happens, use
[`Yoke::attach_to_cart_badly()`] and file a bug.

# Examples

```
# use yoke::Yoke;
# use std::rc::Rc;
# use std::borrow::Cow;
# fn load_from_cache(_filename: &str) -> Rc<[u8]> {
#     // dummy implementation
#     Rc::new([0x5, 0, 0, 0, 0, 0, 0, 0, 0x68, 0x65, 0x6c, 0x6c, 0x6f])
# }

fn load_object(filename: &str) -> Yoke<Cow<'static, str>, Rc<[u8]>> {
    let rc: Rc<[u8]> = load_from_cache(filename);
    Yoke::<Cow<'static, str>, Rc<[u8]>>::attach_to_cart(rc, |data: &[u8]| {
        // essentially forcing a #[serde(borrow)]
        Cow::Borrowed(bincode::deserialize(data).unwrap())
    })
}

let yoke: Yoke<Cow<str>, _> = load_object("filename.bincode");
assert_eq!(&**yoke.get(), "hello");
assert!(matches!(yoke.get(), &Cow::Borrowed(_)));
```

Write the number of consumed bytes to a local variable:

```
# use yoke::Yoke;
# use std::rc::Rc;
# use std::borrow::Cow;
# fn load_from_cache(_filename: &str) -> Rc<[u8]> {
#     // dummy implementation
#     Rc::new([0x5, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0, 0, 0])
# }

fn load_object(
    filename: &str,
) -> (Yoke<Cow<'static, str>, Rc<[u8]>>, usize) {
    let rc: Rc<[u8]> = load_from_cache(filename);
    let mut bytes_remaining = 0;
    let bytes_remaining = &mut bytes_remaining;
    let yoke = Yoke::<Cow<'static, str>, Rc<[u8]>>::attach_to_cart(
        rc,
        |data: &[u8]| {
            let mut d = postcard::Deserializer::from_bytes(data);
            let output = serde::Deserialize::deserialize(&mut d);
            *bytes_remaining = d.finalize().unwrap().len();
            Cow::Borrowed(output.unwrap())
        },
    );
    (yoke, *bytes_remaining)
}

let (yoke, bytes_remaining) = load_object("filename.postcard");
assert_eq!(&**yoke.get(), "hello");
assert!(matches!(yoke.get(), &Cow::Borrowed(_)));
assert_eq!(bytes_remaining, 3);
```

```rust
fn attach_to_cart<F>(cart: C, f: F) -> Self
```



## yoke::yoke::Yoke::attach_to_cart_badly

*Function*

Use [`Yoke::attach_to_cart()`].

This was needed because the pre-1.61 compiler couldn't always handle the [`FnOnce`] trait bound.

```rust
fn attach_to_cart_badly(cart: C, f: fn(...)) -> Self
```



## yoke::yoke::Yoke::backing_cart

*Function*

Get a reference to the backing cart.

This can be useful when building caches, etc. However, if you plan to store the cart
separately from the yoke, read the note of caution below in [`Yoke::into_backing_cart`].

```rust
fn backing_cart(self: &Self) -> &C
```



## yoke::yoke::Yoke::convert_cart_into_option_pointer

*Function*

Converts a `Yoke<Y, Option<C>>` to `Yoke<Y, CartableOptionPointer<C>>`
for better niche optimization when stored as a field.

# Examples

```
use std::borrow::Cow;
use yoke::Yoke;

let yoke: Yoke<Cow<[u8]>, Box<Vec<u8>>> =
    Yoke::attach_to_cart(vec![10, 20, 30].into(), |c| c.into());

let yoke_option = yoke.wrap_cart_in_option();
let yoke_option_pointer = yoke_option.convert_cart_into_option_pointer();
```

The niche improves stack sizes:

```
use yoke::Yoke;
use yoke::cartable_ptr::CartableOptionPointer;
use std::rc::Rc;

// The data struct is 6 words:
# #[derive(yoke::Yokeable)]
# struct MyDataStruct<'a> {
#     _s: (usize, usize, usize, usize),
#     _p: &'a str,
# }
const W: usize = size_of::<usize>();
assert_eq!(W * 6, size_of::<MyDataStruct>());

// An enum containing the data struct with an `Option<Rc>` cart is 8 words:
enum StaticOrYoke1 {
    Static(&'static MyDataStruct<'static>),
    Yoke(Yoke<MyDataStruct<'static>, Option<Rc<String>>>),
}
assert_eq!(W * 8, size_of::<StaticOrYoke1>());

// When using `CartableOptionPointer``, we need only 7 words for the same behavior:
enum StaticOrYoke2 {
    Static(&'static MyDataStruct<'static>),
    Yoke(Yoke<MyDataStruct<'static>, CartableOptionPointer<Rc<String>>>),
}
assert_eq!(W * 7, size_of::<StaticOrYoke2>());
```

```rust
fn convert_cart_into_option_pointer(self: Self) -> Yoke<Y, CartableOptionPointer<C>>
```



## yoke::yoke::Yoke::erase_arc_cart

*Function*

Allows type-erasing the cart in a `Yoke<Y, Arc<C>>`.

The yoke only carries around a cart type `C` for its destructor,
since it needs to be able to guarantee that its internal references
are valid for the lifetime of the Yoke. As such, the actual type of the
Cart is not very useful unless you wish to extract data out of it
via [`Yoke::backing_cart()`]. Erasing the cart allows for one to mix
[`Yoke`]s obtained from different sources.

In case the cart type `C` is not already an `Arc<T>`, you can use
[`Yoke::wrap_cart_in_arc()`] to wrap it.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```rust
use std::sync::Arc;
use yoke::erased::ErasedArcCart;
use yoke::Yoke;

let buffer1: Arc<String> = Arc::new("   foo bar baz  ".into());
let buffer2: Box<String> = Box::new("  baz quux  ".into());

let yoke1 =
    Yoke::<&'static str, _>::attach_to_cart(buffer1, |arc| arc.trim());
let yoke2 = Yoke::<&'static str, _>::attach_to_cart(buffer2, |b| b.trim());

let erased1: Yoke<_, ErasedArcCart> = yoke1.erase_arc_cart();
// Wrap the Box in an Rc to make it compatible
let erased2: Yoke<_, ErasedArcCart> =
    yoke2.wrap_cart_in_arc().erase_arc_cart();

// Now erased1 and erased2 have the same type!
```

```rust
fn erase_arc_cart(self: Self) -> Yoke<Y, ErasedArcCart>
```



## yoke::yoke::Yoke::erase_box_cart

*Function*

Allows type-erasing the cart in a `Yoke<Y, Box<C>>`.

The yoke only carries around a cart type `C` for its destructor,
since it needs to be able to guarantee that its internal references
are valid for the lifetime of the Yoke. As such, the actual type of the
Cart is not very useful unless you wish to extract data out of it
via [`Yoke::backing_cart()`]. Erasing the cart allows for one to mix
[`Yoke`]s obtained from different sources.

In case the cart type `C` is not already `Box<T>`, you can use
[`Yoke::wrap_cart_in_box()`] to wrap it.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```rust
use std::rc::Rc;
use yoke::erased::ErasedBoxCart;
use yoke::Yoke;

let buffer1: Rc<String> = Rc::new("   foo bar baz  ".into());
let buffer2: Box<String> = Box::new("  baz quux  ".into());

let yoke1 =
    Yoke::<&'static str, _>::attach_to_cart(buffer1, |rc| rc.trim());
let yoke2 = Yoke::<&'static str, _>::attach_to_cart(buffer2, |b| b.trim());

// Wrap the Rc in an Box to make it compatible
let erased1: Yoke<_, ErasedBoxCart> =
    yoke1.wrap_cart_in_box().erase_box_cart();
let erased2: Yoke<_, ErasedBoxCart> = yoke2.erase_box_cart();

// Now erased1 and erased2 have the same type!
```

```rust
fn erase_box_cart(self: Self) -> Yoke<Y, ErasedBoxCart>
```



## yoke::yoke::Yoke::erase_rc_cart

*Function*

Allows type-erasing the cart in a `Yoke<Y, Rc<C>>`.

The yoke only carries around a cart type `C` for its destructor,
since it needs to be able to guarantee that its internal references
are valid for the lifetime of the Yoke. As such, the actual type of the
Cart is not very useful unless you wish to extract data out of it
via [`Yoke::backing_cart()`]. Erasing the cart allows for one to mix
[`Yoke`]s obtained from different sources.

In case the cart type `C` is not already an `Rc<T>`, you can use
[`Yoke::wrap_cart_in_rc()`] to wrap it.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```rust
use std::rc::Rc;
use yoke::erased::ErasedRcCart;
use yoke::Yoke;

let buffer1: Rc<String> = Rc::new("   foo bar baz  ".into());
let buffer2: Box<String> = Box::new("  baz quux  ".into());

let yoke1 =
    Yoke::<&'static str, _>::attach_to_cart(buffer1, |rc| rc.trim());
let yoke2 = Yoke::<&'static str, _>::attach_to_cart(buffer2, |b| b.trim());

let erased1: Yoke<_, ErasedRcCart> = yoke1.erase_rc_cart();
// Wrap the Box in an Rc to make it compatible
let erased2: Yoke<_, ErasedRcCart> =
    yoke2.wrap_cart_in_rc().erase_rc_cart();

// Now erased1 and erased2 have the same type!
```

```rust
fn erase_rc_cart(self: Self) -> Yoke<Y, ErasedRcCart>
```



## yoke::yoke::Yoke::get

*Function*

Obtain a valid reference to the yokeable data

This essentially transforms the lifetime of the internal yokeable data to
be valid.
For example, if you're working with a `Yoke<Cow<'static, T>, C>`, this
will return an `&'a Cow<'a, T>`

# Example

```rust
# use yoke::Yoke;
# use std::rc::Rc;
# use std::borrow::Cow;
# fn load_from_cache(_filename: &str) -> Rc<[u8]> {
#     // dummy implementation
#     Rc::new([0x5, 0, 0, 0, 0, 0, 0, 0, 0x68, 0x65, 0x6c, 0x6c, 0x6f])
# }
#
# fn load_object(filename: &str) -> Yoke<Cow<'static, str>, Rc<[u8]>> {
#     let rc: Rc<[u8]> = load_from_cache(filename);
#     Yoke::<Cow<'static, str>, Rc<[u8]>>::attach_to_cart(rc, |data: &[u8]| {
#         Cow::Borrowed(bincode::deserialize(data).unwrap())
#     })
# }

// load_object() defined in the example at the top of this page
let yoke: Yoke<Cow<str>, _> = load_object("filename.bincode");
assert_eq!(yoke.get(), "hello");
```

```rust
fn get<'a>(self: &'a Self) -> &'a <Y as Yokeable>::Output
```



## yoke::yoke::Yoke::into_backing_cart

*Function*

Get the backing cart by value, dropping the yokeable object.

**Caution:** Calling this method could cause information saved in the yokeable object but
not the cart to be lost. Use this method only if the yokeable object cannot contain its
own information.

# Example

Good example: the yokeable object is only a reference, so no information can be lost.

```
use yoke::Yoke;

let local_data = "foo".to_owned();
let yoke = Yoke::<&'static str, Box<String>>::attach_to_zero_copy_cart(
    Box::new(local_data),
);
assert_eq!(*yoke.get(), "foo");

// Get back the cart
let cart = yoke.into_backing_cart();
assert_eq!(&*cart, "foo");
```

Bad example: information specified in `.with_mut()` is lost.

```
use std::borrow::Cow;
use yoke::Yoke;

let local_data = "foo".to_owned();
let mut yoke =
    Yoke::<Cow<'static, str>, Box<String>>::attach_to_zero_copy_cart(
        Box::new(local_data),
    );
assert_eq!(yoke.get(), "foo");

// Override data in the cart
yoke.with_mut(|cow| {
    let mut_str = cow.to_mut();
    mut_str.clear();
    mut_str.push_str("bar");
});
assert_eq!(yoke.get(), "bar");

// Get back the cart
let cart = yoke.into_backing_cart();
assert_eq!(&*cart, "foo"); // WHOOPS!
```

```rust
fn into_backing_cart(self: Self) -> C
```



## yoke::yoke::Yoke::map_project

*Function*

Allows one to "project" a yoke to perform a transformation on the data, potentially
looking at a subfield, and producing a new yoke. This will move cart, and the provided
transformation is only allowed to use data known to be borrowed from the cart.

If producing the new [`Yokeable`] `P` requires access to the cart in addition to the old
`Y`, then [`Yoke::map_with_cart`] can be used if the cart satisfies additional constraints.

The callback takes an additional `PhantomData<&()>` parameter to anchor lifetimes
(see [#86702](https://github.com/rust-lang/rust/issues/86702)) This parameter
should just be ignored in the callback.

This can be used, for example, to transform data from one format to another:

```
# use std::rc::Rc;
# use yoke::Yoke;
#
fn slice(y: Yoke<&'static str, Rc<[u8]>>) -> Yoke<&'static [u8], Rc<[u8]>> {
    y.map_project(move |yk, _| yk.as_bytes())
}
```

This can also be used to create a yoke for a subfield

```
# use yoke::{Yoke, Yokeable};
# use std::mem;
# use std::rc::Rc;
#
// also safely implements Yokeable<'a>
struct Bar<'a> {
    string_1: &'a str,
    string_2: &'a str,
}

fn map_project_string_1(
    bar: Yoke<Bar<'static>, Rc<[u8]>>,
) -> Yoke<&'static str, Rc<[u8]>> {
    bar.map_project(|bar, _| bar.string_1)
}

#
# unsafe impl<'a> Yokeable<'a> for Bar<'static> {
#     type Output = Bar<'a>;
#     fn transform(&'a self) -> &'a Bar<'a> {
#         self
#     }
#
#     fn transform_owned(self) -> Bar<'a> {
#         // covariant lifetime cast, can be done safely
#         self
#     }
#
#     unsafe fn make(from: Bar<'a>) -> Self {
#         unsafe { mem::transmute::<Self::Output, Self>(from) }
#     }
#
#     fn transform_mut<F>(&'a mut self, f: F)
#     where
#         F: 'static + FnOnce(&'a mut Self::Output),
#     {
#         unsafe { f(mem::transmute::<&mut Self, &mut Self::Output>(self)) }
#     }
# }
```

```rust
fn map_project<P, F>(self: Self, f: F) -> Yoke<P, C>
```



## yoke::yoke::Yoke::map_project_cloned

*Function*

This is similar to [`Yoke::map_project`], however it does not move
[`Self`] and instead clones the cart (only if the cart is a [`CloneableCart`])

This is a bit more efficient than cloning the [`Yoke`] and then calling [`Yoke::map_project`]
because then it will not clone fields that are going to be discarded.

```rust
fn map_project_cloned<'this, P, F>(self: &'this Self, f: F) -> Yoke<P, C>
```



## yoke::yoke::Yoke::map_with_cart

*Function*

Allows one to produce a new yoke from both the cart and the old yoke. This will move the
cart, and the provided transformation is only allowed to use data known to be borrowed from
the cart.

If access to the old [`Yokeable`] `Y` is sufficient to produce the new [`Yokeable`] `P`,
then [`Yoke::map_project`] should be preferred, as `map_with_cart` places additional
constraints on the cart.

This can be used, for example, to transform data between two formats, one of which contains
more data:

```
# use yoke::{Yoke, Yokeable};
# use std::mem;
# use std::rc::Rc;
#
// Both structs have `first_line`, which won't need to be recomputed in `map_with_cart`.
// They also safely implement `Yokeable<'a>`
struct Foo<'a> {
    first_line: Option<&'a str>,
}
struct Bar<'a> {
    first_line: Option<&'a str>,
    last_line: Option<&'a str>,
}

fn foo_to_bar(
    foo: Yoke<Foo<'static>, Rc<str>>,
) -> Yoke<Bar<'static>, Rc<str>> {
    foo.map_with_cart(|foo, cart| {
        Bar {
            first_line: foo.first_line,
            last_line: cart.lines().next_back(),
        }
    })
}

fn bar_to_foo(
    bar: Yoke<Bar<'static>, Rc<str>>,
) -> Yoke<Foo<'static>, Rc<str>> {
    bar.map_project(|bar, _| {
        Foo {
            first_line: bar.first_line,
        }
    })
}

#
# unsafe impl<'a> Yokeable<'a> for Foo<'static> {
#     type Output = Foo<'a>;
#     fn transform(&'a self) -> &'a Foo<'a> {
#         self
#     }
#
#     fn transform_owned(self) -> Foo<'a> {
#         // covariant lifetime cast, can be done safely
#         self
#     }
#
#     unsafe fn make(from: Foo<'a>) -> Self {
#         unsafe { mem::transmute::<Self::Output, Self>(from) }
#     }
#
#     fn transform_mut<F>(&'a mut self, f: F)
#     where
#         F: 'static + FnOnce(&'a mut Self::Output),
#     {
#         unsafe { f(mem::transmute::<&mut Self, &mut Self::Output>(self)) }
#     }
# }
#
# unsafe impl<'a> Yokeable<'a> for Bar<'static> {
#     type Output = Bar<'a>;
#     fn transform(&'a self) -> &'a Bar<'a> {
#         self
#     }
#
#     fn transform_owned(self) -> Bar<'a> {
#         // covariant lifetime cast, can be done safely
#         self
#     }
#
#     unsafe fn make(from: Bar<'a>) -> Self {
#         unsafe { mem::transmute::<Self::Output, Self>(from) }
#     }
#
#     fn transform_mut<F>(&'a mut self, f: F)
#     where
#         F: 'static + FnOnce(&'a mut Self::Output),
#     {
#         unsafe { f(mem::transmute::<&mut Self, &mut Self::Output>(self)) }
#     }
# }
```

```rust
fn map_with_cart<P, F>(self: Self, f: F) -> Yoke<P, C>
```



## yoke::yoke::Yoke::new_always_owned

*Function*

Construct a new [`Yoke`] from static data. There will be no
references to `cart` here since [`Yokeable`]s are `'static`,
this is good for e.g. constructing fully owned
[`Yoke`]s with no internal borrowing.

This is similar to [`Yoke::new_owned()`] but it does not allow you to
mix the [`Yoke`] with borrowed data. This is primarily useful
for using [`Yoke`] in generic scenarios.

# Example

```rust
# use yoke::Yoke;
# use std::borrow::Cow;

let owned: Cow<str> = "hello".to_owned().into();
// this yoke can be intermingled with actually-borrowed Yokes
let yoke: Yoke<Cow<str>, ()> = Yoke::new_always_owned(owned);

assert_eq!(yoke.get(), "hello");
```

```rust
fn new_always_owned(yokeable: Y) -> Self
```



## yoke::yoke::Yoke::new_owned

*Function*

Construct a new [`Yoke`] from static data. There will be no
references to `cart` here since [`Yokeable`]s are `'static`,
this is good for e.g. constructing fully owned
[`Yoke`]s with no internal borrowing.

This can be paired with [`Yoke:: wrap_cart_in_option()`] to mix owned
and borrowed data.

If you do not wish to pair this with borrowed data, [`Yoke::new_always_owned()`] can
be used to get a [`Yoke`] API on always-owned data.

# Example

```rust
# use yoke::Yoke;
# use std::borrow::Cow;
# use std::rc::Rc;

let owned: Cow<str> = "hello".to_owned().into();
// this yoke can be intermingled with actually-borrowed Yokes
let yoke: Yoke<Cow<str>, Option<Rc<[u8]>>> = Yoke::new_owned(owned);

assert_eq!(yoke.get(), "hello");
```

```rust
fn new_owned(yokeable: Y) -> Self
```



## yoke::yoke::Yoke::try_attach_to_cart

*Function*

Construct a [`Yoke`] by yokeing an object to a cart. If an error occurs in the
deserializer function, the error is passed up to the caller.

Call sites for this function may not compile pre-1.61; if this still happens, use
[`Yoke::try_attach_to_cart_badly()`] and file a bug.

```rust
fn try_attach_to_cart<E, F>(cart: C, f: F) -> Result<Self, E>
```



## yoke::yoke::Yoke::try_attach_to_cart_badly

*Function*

Use [`Yoke::try_attach_to_cart()`].

This was needed because the pre-1.61 compiler couldn't always handle the [`FnOnce`] trait bound.

```rust
fn try_attach_to_cart_badly<E>(cart: C, f: fn(...)) -> Result<Self, E>
```



## yoke::yoke::Yoke::try_map_project

*Function*

This is similar to [`Yoke::map_project`], however it can also bubble up an error
from the callback.

```
# use std::rc::Rc;
# use yoke::Yoke;
# use std::str::{self, Utf8Error};
#
fn slice(
    y: Yoke<&'static [u8], Rc<[u8]>>,
) -> Result<Yoke<&'static str, Rc<[u8]>>, Utf8Error> {
    y.try_map_project(move |bytes, _| str::from_utf8(bytes))
}
```

This can also be used to create a yoke for a subfield

```
# use yoke::{Yoke, Yokeable};
# use std::mem;
# use std::rc::Rc;
# use std::str::{self, Utf8Error};
#
// also safely implements Yokeable<'a>
struct Bar<'a> {
    bytes_1: &'a [u8],
    string_2: &'a str,
}

fn map_project_string_1(
    bar: Yoke<Bar<'static>, Rc<[u8]>>,
) -> Result<Yoke<&'static str, Rc<[u8]>>, Utf8Error> {
    bar.try_map_project(|bar, _| str::from_utf8(bar.bytes_1))
}

#
# unsafe impl<'a> Yokeable<'a> for Bar<'static> {
#     type Output = Bar<'a>;
#     fn transform(&'a self) -> &'a Bar<'a> {
#         self
#     }
#
#     fn transform_owned(self) -> Bar<'a> {
#         // covariant lifetime cast, can be done safely
#         self
#     }
#
#     unsafe fn make(from: Bar<'a>) -> Self {
#         unsafe { mem::transmute::<Self::Output, Self>(from) }
#     }
#
#     fn transform_mut<F>(&'a mut self, f: F)
#     where
#         F: 'static + FnOnce(&'a mut Self::Output),
#     {
#         unsafe { f(mem::transmute::<&mut Self, &mut Self::Output>(self)) }
#     }
# }
```

```rust
fn try_map_project<P, F, E>(self: Self, f: F) -> Result<Yoke<P, C>, E>
```



## yoke::yoke::Yoke::try_map_project_cloned

*Function*

This is similar to [`Yoke::try_map_project`], however it does not move
[`Self`] and instead clones the cart (only if the cart is a [`CloneableCart`])

This is a bit more efficient than cloning the [`Yoke`] and then calling [`Yoke::map_project`]
because then it will not clone fields that are going to be discarded.

```rust
fn try_map_project_cloned<'this, P, F, E>(self: &'this Self, f: F) -> Result<Yoke<P, C>, E>
```



## yoke::yoke::Yoke::try_map_with_cart

*Function*

This is similar to [`Yoke::map_with_cart`], but it can also bubble up an error
from the callback.

If access to the old [`Yokeable`] `Y` is sufficient to produce the new [`Yokeable`] `P`,
then [`Yoke::try_map_project`] should be preferred, as `try_map_with_cart` places
additional constraints on the cart.

```
# use std::rc::Rc;
# use yoke::Yoke;
# use std::str::{self, Utf8Error};
#
// Implements `Yokeable`
type P<'a> = (&'a str, Option<&'a u8>);

fn slice(
    y: Yoke<&'static [u8], Rc<[u8]>>,
) -> Result<Yoke<P<'static>, Rc<[u8]>>, Utf8Error> {
    y.try_map_with_cart(move |bytes, cart| {
        Ok((str::from_utf8(bytes)?, bytes.first()))
    })
}
```

```rust
fn try_map_with_cart<P, F, E>(self: Self, f: F) -> Result<Yoke<P, C>, E>
```



## yoke::yoke::Yoke::with_mut

*Function*

Mutate the stored [`Yokeable`] data.

If the callback needs to return `'static` data, then [`Yoke::with_mut_return`] can be
used until the next breaking release of `yoke`, at which time the callback to this
function will be able to return any `'static` data.

See [`Yokeable::transform_mut()`] for why this operation is safe.

# Example

This can be used to partially mutate the stored data, provided
no _new_ borrowed data is introduced.

```rust
# use yoke::{Yoke, Yokeable};
# use std::rc::Rc;
# use std::borrow::Cow;
# use std::mem;
# fn load_from_cache(_filename: &str) -> Rc<[u8]> {
#     // dummy implementation
#     Rc::new([0x5, 0, 0, 0, 0, 0, 0, 0, 0x68, 0x65, 0x6c, 0x6c, 0x6f])
# }
#
# fn load_object(filename: &str) -> Yoke<Bar<'static>, Rc<[u8]>> {
#     let rc: Rc<[u8]> = load_from_cache(filename);
#     Yoke::<Bar<'static>, Rc<[u8]>>::attach_to_cart(rc, |data: &[u8]| {
#         // A real implementation would properly deserialize `Bar` as a whole
#         Bar {
#             numbers: Cow::Borrowed(bincode::deserialize(data).unwrap()),
#             string: Cow::Borrowed(bincode::deserialize(data).unwrap()),
#             owned: Vec::new(),
#         }
#     })
# }

#[derive(Yokeable)]
struct Bar<'a> {
    numbers: Cow<'a, [u8]>,
    string: Cow<'a, str>,
    owned: Vec<u8>,
}

// `load_object()` deserializes an object from a file
let mut bar: Yoke<Bar, _> = load_object("filename.bincode");
assert_eq!(bar.get().string, "hello");
assert!(matches!(bar.get().string, Cow::Borrowed(_)));
assert_eq!(&*bar.get().numbers, &[0x68, 0x65, 0x6c, 0x6c, 0x6f]);
assert!(matches!(bar.get().numbers, Cow::Borrowed(_)));
assert_eq!(&*bar.get().owned, &[]);

bar.with_mut(|bar| {
    bar.string.to_mut().push_str(" world");
    bar.owned.extend_from_slice(&[1, 4, 1, 5, 9]);
});

assert_eq!(bar.get().string, "hello world");
assert!(matches!(bar.get().string, Cow::Owned(_)));
assert_eq!(&*bar.get().owned, &[1, 4, 1, 5, 9]);
// Unchanged and still Cow::Borrowed
assert_eq!(&*bar.get().numbers, &[0x68, 0x65, 0x6c, 0x6c, 0x6f]);
assert!(matches!(bar.get().numbers, Cow::Borrowed(_)));
```

```rust
fn with_mut<'a, F>(self: &'a  mut Self, f: F)
```



## yoke::yoke::Yoke::with_mut_return

*Function*

Mutate the stored [`Yokeable`] data, and return `'static` data (possibly just `()`).

See [`Yokeable::transform_mut()`] for why this operation is safe, noting that no
`'static`.

### Will be removed
This method will be removed on the next breaking release of `yoke`, when the callback of
[`Yoke::with_mut`] will gain the ability to return any `R: 'static` and supersede this
method.

```rust
fn with_mut_return<'a, F, R>(self: &'a  mut Self, f: F) -> R
```



## yoke::yoke::Yoke::wrap_cart_in_arc

*Function*

Helper function allowing one to wrap the cart type `C` in an `Arc<T>`.
Can be paired with [`Yoke::erase_arc_cart()`], or generally used
to make the [`Yoke`] cloneable.

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn wrap_cart_in_arc(self: Self) -> Yoke<Y, Arc<C>>
```



## yoke::yoke::Yoke::wrap_cart_in_box

*Function*

Helper function allowing one to wrap the cart type `C` in a `Box<T>`.
Can be paired with [`Yoke::erase_box_cart()`]

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn wrap_cart_in_box(self: Self) -> Yoke<Y, Box<C>>
```



## yoke::yoke::Yoke::wrap_cart_in_either_a

*Function*

Helper function allowing one to wrap the cart type `C` in an [`EitherCart`].

This function wraps the cart into the `A` variant. To wrap it into the
`B` variant, use [`Self::wrap_cart_in_either_b()`].

For an example, see [`EitherCart`].

```rust
fn wrap_cart_in_either_a<B>(self: Self) -> Yoke<Y, EitherCart<C, B>>
```



## yoke::yoke::Yoke::wrap_cart_in_either_b

*Function*

Helper function allowing one to wrap the cart type `C` in an [`EitherCart`].

This function wraps the cart into the `B` variant. To wrap it into the
`A` variant, use [`Self::wrap_cart_in_either_a()`].

For an example, see [`EitherCart`].

```rust
fn wrap_cart_in_either_b<A>(self: Self) -> Yoke<Y, EitherCart<A, C>>
```



## yoke::yoke::Yoke::wrap_cart_in_rc

*Function*

Helper function allowing one to wrap the cart type `C` in an `Rc<T>`.
Can be paired with [`Yoke::erase_rc_cart()`], or generally used
to make the [`Yoke`] cloneable.

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn wrap_cart_in_rc(self: Self) -> Yoke<Y, Rc<C>>
```



