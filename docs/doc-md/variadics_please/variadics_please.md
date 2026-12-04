**variadics_please**

# Module: variadics_please

## Contents

**Proc Macros**

- [`all_tuples`](#all_tuples) - Helper macro to generate tuple pyramids. Useful to generate scaffolding to work around Rust
- [`all_tuples_enumerated`](#all_tuples_enumerated) - A variant of [`all_tuples!`] that enumerates its output.
- [`all_tuples_with_size`](#all_tuples_with_size) - Helper macro to generate tuple pyramids with their length. Useful to generate scaffolding to

---

## variadics_please::all_tuples

*Function-like Macro*

Helper macro to generate tuple pyramids. Useful to generate scaffolding to work around Rust
lacking variadics. Invoking `all_tuples!(impl_foo, start, end, P, Q, ..)`
invokes `impl_foo` providing ident tuples through arity `start..end`.
If you require the length of the tuple, see [`all_tuples_with_size!`].

# Examples

## Single parameter

```
# use core::marker::PhantomData;
# use variadics_please::all_tuples;
#
struct Foo<T> {
    // ..
#    _phantom: PhantomData<T>
}

trait WrappedInFoo {
    type Tup;
}

macro_rules! impl_wrapped_in_foo {
    ($($T:ident),*) => {
        impl<$($T),*> WrappedInFoo for ($($T,)*) {
            type Tup = ($(Foo<$T>,)*);
        }
    };
}

// start from 0 element to 15 elements
all_tuples!(impl_wrapped_in_foo, 0, 15, T);
// impl_wrapped_in_foo!();
// impl_wrapped_in_foo!(T0);
// impl_wrapped_in_foo!(T0, T1);
// ..
// impl_wrapped_in_foo!(T0 .. T14);
```

# Multiple parameters

```
# use variadics_please::all_tuples;
#
trait Append {
    type Out<Item>;
    fn append<Item>(tup: Self, item: Item) -> Self::Out<Item>;
}

impl Append for () {
    type Out<Item> = (Item,);
    fn append<Item>(_: Self, item: Item) -> Self::Out<Item> {
        (item,)
    }
}

macro_rules! impl_append {
    ($(($P:ident, $p:ident)),*) => {
        impl<$($P),*> Append for ($($P,)*) {
            type Out<Item> = ($($P),*, Item);
            fn append<Item>(($($p,)*): Self, item: Item) -> Self::Out<Item> {
                ($($p),*, item)
            }
        }
    }
}

// start from 1 element to 15 elements
all_tuples!(impl_append, 1, 15, P, p);
// impl_append!((P0, p0));
// impl_append!((P0, p0), (P1, p1));
// impl_append!((P0, p0), (P1, p1), (P2, p2));
// ..
// impl_append!((P0, p0) .. (P14, p14));

// start from 16 elements to 20
all_tuples!(impl_append, 16, 20, P, p);
// impl_append!((P0, p0) .. (P15, p15));
// ..
// impl_append!((P0, p0) .. (P19, p19));
```

**`#[doc(fake_variadic)]`**

To improve the readability of your docs when implementing a trait for
tuples or fn pointers of varying length you can use the rustdoc-internal `fake_variadic` marker.
All your impls are collapsed and shown as a single `impl Trait for (F₁, F₂, …, Fₙ)`.

The `all_tuples!` macro does most of the work for you, the only change to your implementation macro
is that you have to accept attributes using `$(#[$meta:meta])*`.

Since this feature requires a nightly compiler, it's only enabled on docs.rs by default.
Add the following to your lib.rs if not already present:

```
// `rustdoc_internals` is needed for `#[doc(fake_variadics)]`
#![cfg_attr(any(docsrs, docsrs_dep), feature(rustdoc_internals))]
```

```
# use variadics_please::all_tuples;
#
trait Variadic {}

impl Variadic for () {}

macro_rules! impl_variadic {
    ($(#[$meta:meta])* $(($P:ident, $p:ident)),*) => {
        $(#[$meta])*
        impl<$($P),*> Variadic for ($($P,)*) {}
    }
}

all_tuples!(#[doc(fake_variadic)] impl_variadic, 1, 15, P, p);
```

```rust
all_tuples!(...)
```



## variadics_please::all_tuples_enumerated

*Function-like Macro*

A variant of [`all_tuples!`] that enumerates its output.

In particular, the tuples used by the inner macro will themselves be composed
of tuples which contain the index.

For example, with a single parameter:
```
# use variadics_please::all_tuples_enumerated;

trait Squawk {
    fn squawk(&self);
}

// If every type in a tuple is `Squawk`, the tuple can squawk by having its
// constituents squawk sequentially:
macro_rules! impl_squawk {
    ($(($n:tt, $T:ident)),*) => {
        impl<$($T: Squawk),*> Squawk for ($($T,)*) {
            fn squawk(&self) {
                $(
                    self.$n.squawk();
                )*
            }
        }
    };
}

all_tuples_enumerated!(impl_squawk, 1, 15, T);
// impl_squawk!((0, T0));
// impl_squawk!((0, T0), (1, T1));
// ..
// impl_squawk!((0, T0) .. (14, T14));

all_tuples_enumerated!(impl_squawk, 16, 20, T);
// impl_append!((0, T0) .. (15, T15));
// ..
// impl_append!((0, T0) .. (19, T19));
```

With multiple parameters, the result is similar, but with the additional parameters
included in each tuple; e.g.:
```ignore
all_tuples_enumerated!(impl_squawk, 1, 15, P, p);
// impl_squawk!((0, P0, p0));
// impl_squawk!((0, P0, p0), (1, P1, p1));
// ..
// impl_squawk!((0, P0, p0) .. (14, P14, p14));

all_tuples_enumerated!(impl_append, 16, 20, P, p);
// impl_append!((0, P0, p0) .. (15, P15, p15));
// ..
// impl_append!((0, P0, p0) .. (19, P19, p19));
```

```rust
all_tuples_enumerated!(...)
```



## variadics_please::all_tuples_with_size

*Function-like Macro*

Helper macro to generate tuple pyramids with their length. Useful to generate scaffolding to
work around Rust lacking variadics. Invoking `all_tuples_with_size!(impl_foo, start, end, P, Q, ..)`
invokes `impl_foo` providing ident tuples through arity `start..end` preceded by their length.
If you don't require the length of the tuple, see [`all_tuples!`].

# Examples

## Single parameter

```
# use core::marker::PhantomData;
# use variadics_please::all_tuples_with_size;
#
struct Foo<T> {
    // ..
#    _phantom: PhantomData<T>
}

trait WrappedInFoo {
    type Tup;
    const LENGTH: usize;
}

macro_rules! impl_wrapped_in_foo {
    ($N:expr, $($T:ident),*) => {
        impl<$($T),*> WrappedInFoo for ($($T,)*) {
            type Tup = ($(Foo<$T>,)*);
            const LENGTH: usize = $N;
        }
    };
}

all_tuples_with_size!(impl_wrapped_in_foo, 0, 15, T);
// impl_wrapped_in_foo!(0);
// impl_wrapped_in_foo!(1, T0);
// impl_wrapped_in_foo!(2, T0, T1);
// ..
// impl_wrapped_in_foo!(15, T0 .. T14);

all_tuples_with_size!(impl_wrapped_in_foo, 16, 20, T);
// impl_wrapped_in_foo!(16, T0 .. T15);
// ..
// impl_wrapped_in_foo!(20, T0 .. T19);
```

## Multiple parameters

```
# use variadics_please::all_tuples_with_size;
#
trait Append {
    type Out<Item>;
    fn append<Item>(tup: Self, item: Item) -> Self::Out<Item>;
}

impl Append for () {
    type Out<Item> = (Item,);
    fn append<Item>(_: Self, item: Item) -> Self::Out<Item> {
        (item,)
    }
}

macro_rules! impl_append {
    ($N:expr, $(($P:ident, $p:ident)),*) => {
        impl<$($P),*> Append for ($($P,)*) {
            type Out<Item> = ($($P),*, Item);
            fn append<Item>(($($p,)*): Self, item: Item) -> Self::Out<Item> {
                ($($p),*, item)
            }
        }
    }
}

all_tuples_with_size!(impl_append, 1, 15, P, p);
// impl_append!(1, (P0, p0));
// impl_append!(2, (P0, p0), (P1, p1));
// impl_append!(3, (P0, p0), (P1, p1), (P2, p2));
// ..
// impl_append!(15, (P0, p0) .. (P14, p14));

all_tuples_with_size!(impl_append, 16, 20, P, p);
// impl_append!(16, (P0, p0) .. (P15, p15));
// ..
// impl_append!(20, (P0, p0) .. (P19, p19));
```

**`#[doc(fake_variadic)]`**

To improve the readability of your docs when implementing a trait for
tuples or fn pointers of varying length you can use the rustdoc-internal `fake_variadic` marker.
All your impls are collapsed and shown as a single `impl Trait for (F₁, F₂, …, Fₙ)`.

The `all_tuples!` macro does most of the work for you, the only change to your implementation macro
is that you have to accept attributes using `$(#[$meta:meta])*`.

Since this feature requires a nightly compiler, it's only enabled on docs.rs by default.
Add the following to your lib.rs if not already present:

```
// `rustdoc_internals` is needed for `#[doc(fake_variadics)]`
#![cfg_attr(any(docsrs, docsrs_dep), feature(rustdoc_internals))]
```

```
# use variadics_please::all_tuples_with_size;
#
trait Variadic {}

impl Variadic for () {}

macro_rules! impl_variadic {
    ($N:expr, $(#[$meta:meta])* $(($P:ident, $p:ident)),*) => {
        $(#[$meta])*
        impl<$($P),*> Variadic for ($($P,)*) {}
    }
}

all_tuples_with_size!(#[doc(fake_variadic)] impl_variadic, 1, 15, P, p);
```

```rust
all_tuples_with_size!(...)
```



