**yoke > yokeable**

# Module: yokeable

## Contents

**Traits**

- [`Yokeable`](#yokeable) - The `Yokeable<'a>` trait is implemented on the `'static` version of any zero-copy type; for

---

## yoke::yokeable::Yokeable

*Trait*

The `Yokeable<'a>` trait is implemented on the `'static` version of any zero-copy type; for
example, `Cow<'static, T>` implements `Yokeable<'a>` (for all `'a`).

One can use
`Yokeable::Output` on this trait to obtain the "lifetime'd" value of the `Cow<'static, T>`,
e.g. `<Cow<'static, T> as Yokeable<'a>'>::Output` is `Cow<'a, T>`.

A [`Yokeable`] type is essentially one with a covariant lifetime parameter,
matched to the parameter in the trait definition. The trait allows one to cast
the covariant lifetime to and from `'static`.

**Most of the time, if you need to implement [`Yokeable`], you should be able to use the safe
[`#[derive(Yokeable)]`](yoke_derive::Yokeable) custom derive.**

While Rust does not yet have GAT syntax, for the purpose of this documentation
we shall refer to "`Self` with a lifetime `'a`" with the syntax `Self<'a>`.
Self<'static> is a stand-in for the HKT Self<'_>: lifetime -> type.

With this terminology, [`Yokeable`]  exposes ways to cast between `Self<'static>` and `Self<'a>` generically.
This is useful for turning covariant lifetimes to _dynamic_ lifetimes, where `'static` is
used as a way to "erase" the lifetime.

# Safety

This trait is safe to implement on types with a _covariant_ lifetime parameter, i.e. one where
[`Self::transform()`]'s body can simply be `{ self }`. This will occur when the lifetime
parameter is used within references, but not in the arguments of function pointers or in mutable
positions (either in `&mut` or via interior mutability)

This trait must be implemented on the `'static` version of such a type, e.g. one should
implement `Yokeable<'a>` (for all `'a`) on `Cow<'static, T>`.

This trait is also safe to implement on types that do not borrow memory.

There are further constraints on implementation safety on individual methods.

# Implementation example

Implementing this trait manually is unsafe. Where possible, you should use the safe
[`#[derive(Yokeable)]`](yoke_derive::Yokeable) custom derive instead. We include an example
in case you have your own zero-copy abstractions you wish to make yokeable.

```rust
# use yoke::Yokeable;
# use std::borrow::Cow;
# use std::{mem, ptr};
struct Bar<'a> {
    numbers: Cow<'a, [u8]>,
    string: Cow<'a, str>,
    owned: Vec<u8>,
}

unsafe impl<'a> Yokeable<'a> for Bar<'static> {
    type Output = Bar<'a>;
    fn transform(&'a self) -> &'a Bar<'a> {
        // covariant lifetime cast, can be done safely
        self
    }

    fn transform_owned(self) -> Bar<'a> {
        // covariant lifetime cast, can be done safely
        self
    }

    unsafe fn make(from: Bar<'a>) -> Self {
        unsafe { mem::transmute::<Self::Output, Self>(from) }
    }

    fn transform_mut<F>(&'a mut self, f: F)
    where
        F: 'static + FnOnce(&'a mut Self::Output),
    {
        unsafe { f(mem::transmute::<&mut Self, &mut Self::Output>(self)) }
    }
}
```

**Methods:**

- `Output`: This type MUST be `Self` with the `'static` replaced with `'a`, i.e. `Self<'a>`
- `transform`: This method must cast `self` between `&'a Self<'static>` and `&'a Self<'a>`.
- `transform_owned`: This method must cast `self` between `Self<'static>` and `Self<'a>`.
- `make`: This method can be used to cast away `Self<'a>`'s lifetime.
- `transform_mut`: This method must cast `self` between `&'a mut Self<'static>` and `&'a mut Self<'a>`,



