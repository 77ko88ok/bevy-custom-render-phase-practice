**yoke > yoke**

# Module: yoke

## Contents

**Structs**

- [`Yoke`](#yoke) - A Cow-like borrowed object "yoked" to its backing data.

**Traits**

- [`CloneableCart`](#cloneablecart) - This trait marks cart types that do not change source on cloning

---

## yoke::yoke::CloneableCart

*Trait*

This trait marks cart types that do not change source on cloning

This is conceptually similar to [`stable_deref_trait::CloneStableDeref`],
however [`stable_deref_trait::CloneStableDeref`] is not (and should not) be
implemented on [`Option`] (since it's not [`Deref`]). [`CloneableCart`] essentially is
"if there _is_ data to borrow from here, cloning the cart gives you an additional
handle to the same data".

# Safety
This trait is safe to implement on `StableDeref` types which, once `Clone`d, point to the same underlying data and retain ownership.

This trait can also be implemented on aggregates of such types like `Option<T: CloneableCart>` and `(T: CloneableCart, U: CloneableCart)`.

Essentially, all data that could be referenced by a Yokeable (i.e. data that is referenced via a [`StableDeref`]) must retain the same
pointer and ownership semantics once cloned.



## yoke::yoke::Yoke

*Struct*

A Cow-like borrowed object "yoked" to its backing data.

This allows things like zero copy deserialized data to carry around
shared references to their backing buffer, by "erasing" their static lifetime
and turning it into a dynamically managed one.

`Y` (the [`Yokeable`]) is the object containing the references,
and will typically be of the form `Foo<'static>`. The `'static` is
not the actual lifetime of the data, rather it is a convenient way to mark the
erased lifetime and make it dynamic.

`C` is the "cart", which `Y` may contain references to. After the yoke is constructed,
the cart serves little purpose except to guarantee that `Y`'s references remain valid
for as long as the yoke remains in memory (by calling the destructor at the appropriate moment).

The primary constructor for [`Yoke`] is [`Yoke::attach_to_cart()`]. Several variants of that
constructor are provided to serve numerous types of call sites and `Yoke` signatures.

The key behind this type is [`Yoke::get()`], where calling [`.get()`][Yoke::get] on a type like
`Yoke<Cow<'static, str>, _>` will get you a short-lived `&'a Cow<'a, str>`, restricted to the
lifetime of the borrow used during `.get()`. This is entirely safe since the `Cow` borrows from
the cart type `C`, which cannot be interfered with as long as the `Yoke` is borrowed by `.get
()`. `.get()` protects access by essentially reifying the erased lifetime to a safe local one
when necessary.

Furthermore, there are various [`.map_project()`][Yoke::map_project] methods that allow turning a `Yoke`
into another `Yoke` containing a different type that may contain elements of the original yoked
value. See the [`Yoke::map_project()`] docs for more details.

In general, `C` is a concrete type, but it is also possible for it to be a trait object.

# Example

For example, we can use this to store zero-copy deserialized data in a cache:

```rust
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

let yoke = load_object("filename.bincode");
assert_eq!(&**yoke.get(), "hello");
assert!(matches!(yoke.get(), &Cow::Borrowed(_)));
```

**Generic Parameters:**
- Y
- C

**Methods:**

- `fn try_into_yokeable(self: Self) -> Result<Y, Self>` - Obtain the yokeable out of a `Yoke<Y, CartableOptionPointer<C>>` if possible.
- `fn wrap_cart_in_either_a<B>(self: Self) -> Yoke<Y, EitherCart<C, B>>` - Helper function allowing one to wrap the cart type `C` in an [`EitherCart`].
- `fn wrap_cart_in_either_b<A>(self: Self) -> Yoke<Y, EitherCart<A, C>>` - Helper function allowing one to wrap the cart type `C` in an [`EitherCart`].
- `fn convert_cart_into_option_pointer(self: Self) -> Yoke<Y, CartableOptionPointer<C>>` - Converts a `Yoke<Y, Option<C>>` to `Yoke<Y, CartableOptionPointer<C>>`
- `fn new_owned(yokeable: Y) -> Self` - Construct a new [`Yoke`] from static data. There will be no
- `fn try_into_yokeable(self: Self) -> Result<Y, Self>` - Obtain the yokeable out of a `Yoke<Y, Option<C>>` if possible.
- `fn wrap_cart_in_box(self: Self) -> Yoke<Y, Box<C>>` - Helper function allowing one to wrap the cart type `C` in a `Box<T>`.
- `fn wrap_cart_in_rc(self: Self) -> Yoke<Y, Rc<C>>` - Helper function allowing one to wrap the cart type `C` in an `Rc<T>`.
- `fn wrap_cart_in_arc(self: Self) -> Yoke<Y, Arc<C>>` - Helper function allowing one to wrap the cart type `C` in an `Arc<T>`.
- `fn new_always_owned(yokeable: Y) -> Self` - Construct a new [`Yoke`] from static data. There will be no
- `fn into_yokeable(self: Self) -> Y` - Obtain the yokeable out of a `Yoke<Y, ()>`
- `fn erase_box_cart(self: Self) -> Yoke<Y, ErasedBoxCart>` - Allows type-erasing the cart in a `Yoke<Y, Box<C>>`.
- `fn erase_arc_cart(self: Self) -> Yoke<Y, ErasedArcCart>` - Allows type-erasing the cart in a `Yoke<Y, Arc<C>>`.
- `fn get<'a>(self: &'a Self) -> &'a <Y as Yokeable>::Output` - Obtain a valid reference to the yokeable data
- `fn backing_cart(self: &Self) -> &C` - Get a reference to the backing cart.
- `fn into_backing_cart(self: Self) -> C` - Get the backing cart by value, dropping the yokeable object.
- `fn replace_cart<C2, impl FnOnce(C) -> C2>(self: Self, f: impl Trait) -> Yoke<Y, C2>` - Unsafe function for replacing the cart with another
- `fn with_mut<'a, F>(self: &'a  mut Self, f: F)` - Mutate the stored [`Yokeable`] data.
- `fn with_mut_return<'a, F, R>(self: &'a  mut Self, f: F) -> R` - Mutate the stored [`Yokeable`] data, and return `'static` data (possibly just `()`).
- `fn wrap_cart_in_option(self: Self) -> Yoke<Y, Option<C>>` - Helper function allowing one to wrap the cart type `C` in an `Option<T>`.
- `fn erase_rc_cart(self: Self) -> Yoke<Y, ErasedRcCart>` - Allows type-erasing the cart in a `Yoke<Y, Rc<C>>`.
- `fn map_with_cart<P, F>(self: Self, f: F) -> Yoke<P, C>` - Allows one to produce a new yoke from both the cart and the old yoke. This will move the
- `fn map_with_cart_cloned<'this, P, F>(self: &'this Self, f: F) -> Yoke<P, C>` - This is similar to [`Yoke::map_with_cart`], but it does not move [`Self`] and instead
- `fn try_map_with_cart<P, F, E>(self: Self, f: F) -> Result<Yoke<P, C>, E>` - This is similar to [`Yoke::map_with_cart`], but it can also bubble up an error
- `fn try_map_with_cart_cloned<'this, P, F, E>(self: &'this Self, f: F) -> Result<Yoke<P, C>, E>` - This is similar to [`Yoke::try_map_with_cart`], but it does not move [`Self`] and instead
- `fn map_project<P, F>(self: Self, f: F) -> Yoke<P, C>` - Allows one to "project" a yoke to perform a transformation on the data, potentially
- `fn map_project_cloned<'this, P, F>(self: &'this Self, f: F) -> Yoke<P, C>` - This is similar to [`Yoke::map_project`], however it does not move
- `fn try_map_project<P, F, E>(self: Self, f: F) -> Result<Yoke<P, C>, E>` - This is similar to [`Yoke::map_project`], however it can also bubble up an error
- `fn try_map_project_cloned<'this, P, F, E>(self: &'this Self, f: F) -> Result<Yoke<P, C>, E>` - This is similar to [`Yoke::try_map_project`], however it does not move
- `fn map_project_with_explicit_capture<P, T>(self: Self, capture: T, f: fn(...)) -> Yoke<P, C>` - This is similar to [`Yoke::map_project`], but it works around older versions
- `fn map_project_cloned_with_explicit_capture<'this, P, T>(self: &'this Self, capture: T, f: fn(...)) -> Yoke<P, C>` - This is similar to [`Yoke::map_project_cloned`], but it works around older versions
- `fn try_map_project_with_explicit_capture<P, T, E>(self: Self, capture: T, f: fn(...)) -> Result<Yoke<P, C>, E>` - This is similar to [`Yoke::try_map_project`], but it works around older versions
- `fn try_map_project_cloned_with_explicit_capture<'this, P, T, E>(self: &'this Self, capture: T, f: fn(...)) -> Result<Yoke<P, C>, E>` - This is similar to [`Yoke::try_map_project_cloned`], but it works around older versions
- `fn attach_to_cart<F>(cart: C, f: F) -> Self` - Construct a [`Yoke`] by yokeing an object to a cart in a closure.
- `fn try_attach_to_cart<E, F>(cart: C, f: F) -> Result<Self, E>` - Construct a [`Yoke`] by yokeing an object to a cart. If an error occurs in the
- `fn attach_to_cart_badly(cart: C, f: fn(...)) -> Self` - Use [`Yoke::attach_to_cart()`].
- `fn try_attach_to_cart_badly<E>(cart: C, f: fn(...)) -> Result<Self, E>` - Use [`Yoke::try_attach_to_cart()`].
- `fn attach_to_zero_copy_cart(cart: C) -> Self` - Construct a [`Yoke`]`<Y, C>` from a cart implementing `StableDeref` by zero-copy cloning

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



