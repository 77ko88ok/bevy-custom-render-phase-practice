**typewit > type_ne_ > type_ne_ > TypeNe**

# Module: type_ne_::type_ne_::TypeNe

## Contents

**Functions**

- [`map`](#map) - Maps the type arguments of this `TypeNe`
- [`map_to_arg`](#map_to_arg) - Maps the `L` and `R` arguments of this `TypeNe<L, R>` 
- [`project`](#project) - Maps the type arguments of this `TypeNe`
- [`project_to_arg`](#project_to_arg) - Maps the `L` and `R` arguments of this `TypeNe<L, R>` 
- [`unmap`](#unmap) - Maps the type arguments of this `TypeNe`
- [`unproject`](#unproject) - Maps the type arguments of this `TypeNe`
- [`with_fn`](#with_fn) - Constructs a `TypeNe` by mapping from a 

---

## typewit::type_ne_::type_ne_::TypeNe::map

*Function*

Maps the type arguments of this `TypeNe`
by using the `F` [injective type-level function](crate::InjTypeFn).
 
Use this function over [`project`](Self::project) 
if you want the type of the passed in function to be inferred.
 
# Example
 
```rust
use typewit::{TypeNe, inj_type_fn, type_ne};
 
const NE: TypeNe<u8, u16> = type_ne!(u8, u16);
 
const N3: TypeNe<[u8; 0], [u16; 0]> = NE.map(ArrayFn::NEW);
 
inj_type_fn!{
    struct ArrayFn<const LEN: usize>;
     
    impl<T> T => [T; LEN]
}
```

```rust
fn map<F>(self: TypeNe<L, R>, _func: F) -> TypeNe<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>
```



## typewit::type_ne_::type_ne_::TypeNe::map_to_arg

*Function*

Maps the `L` and `R` arguments of this `TypeNe<L, R>` 
back to any argument of the `F` type-level function that would produce them.
 
Use this function over [`project_to_arg`](Self::project_to_arg) 
if you want the type of the passed in function to be inferred.
 
This operation is possible because `Call<F, LA> !=  Call<F, RA>` implies `LA != RA`,
i.e.: the return values being different implies that the arguments are different.
 
As opposed to [`unmap`](Self::unmap), 
this only requires `F` to implement [`TypeFn`](crate::TypeFn),
and the return type is determined by the caller.
 
# Example
 
Projecting from item type to collections
 
```rust
use typewit::TypeNe;
 
use std::ops::{Range, RangeInclusive};
 
with_typene(typewit::type_ne!(u8, i8));
 
const fn with_typene(ne: TypeNe<u8, i8>) {
    let _: TypeNe<Vec<u8>, [i8; 1]> = ne.map_to_arg(IntoIterFn);
    let _: TypeNe<Option<u8>, Result<i8, ()>> = ne.map_to_arg(IntoIterFn);
    let _: TypeNe<Range<u8>, RangeInclusive<i8>> = ne.map_to_arg(IntoIterFn);
}
 
typewit::type_fn!{
    struct IntoIterFn;
     
    impl<I: IntoIterator> I => I::Item
}
```
 

```rust
fn map_to_arg<F, LA, RA>(self: TypeNe<L, R>, func: F) -> TypeNe<LA, RA>
```



## typewit::type_ne_::type_ne_::TypeNe::project

*Function*

Maps the type arguments of this `TypeNe`
by using the `F` [injective type-level function](crate::InjTypeFn).
 
Use this function over [`map`](Self::map) 
if you want to specify the type of the passed in function explicitly.
 
# Example
 
```rust
use typewit::{TypeNe, inj_type_fn, type_ne};
 
const NE: TypeNe<u8, u16> = type_ne!(u8, u16);
 
const N3: TypeNe<Vec<u8>, Vec<u16>> = NE.project::<VecFn>();
 
inj_type_fn!{
    struct VecFn;
     
    impl<T> T => Vec<T>
}
```

```rust
fn project<F>(self: TypeNe<L, R>) -> TypeNe<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>
```



## typewit::type_ne_::type_ne_::TypeNe::project_to_arg

*Function*

Maps the `L` and `R` arguments of this `TypeNe<L, R>` 
back to any argument of the `F` type-level function that would produce them.
 
Use this function over [`map_to_arg`](Self::map_to_arg) 
if you want to specify the type of the passed in function explicitly.
 
This operation is possible because `Call<F, LA> !=  Call<F, RA>` implies `LA != RA`,
i.e.: the return values being different implies that the arguments are different.
 
As opposed to [`unproject`](Self::unproject), 
this only requires `F` to implement [`TypeFn`](crate::TypeFn),
and the return type is determined by the caller.
 
# Example
 
Projecting from types to smart pointers that point to them.
 
```rust
use typewit::TypeNe;
 
use std::sync::Arc;
 
with_typene(typewit::type_ne!(str, [u8]));
 
const fn with_typene(ne: TypeNe<str, [u8]>) {
    let _: TypeNe<&str, &[u8]> = ne.project_to_arg::<TargetFn, _, _>();
    let _: TypeNe<Arc<str>, Box<[u8]>> = ne.project_to_arg::<TargetFn, _, _>();
    let _: TypeNe<String, Vec<u8>> = ne.project_to_arg::<TargetFn, _, _>();
}
 
typewit::type_fn!{
    struct TargetFn;
     
    impl<I: std::ops::Deref> I => I::Target
}
```
 

```rust
fn project_to_arg<F, LA, RA>(self: TypeNe<L, R>) -> TypeNe<LA, RA>
```



## typewit::type_ne_::type_ne_::TypeNe::unmap

*Function*

Maps the type arguments of this `TypeNe`
by using the [reversed](crate::RevTypeFn) 
version of the `F` type-level function.
 
Use this function over [`unproject`](Self::unproject) 
if you want the type of the passed in function to be inferred.
 
# Example
 
```rust
use typewit::{TypeNe, inj_type_fn, type_ne};
 
use std::cmp::Ordering as CmpOrdering;
use std::sync::atomic::Ordering as MemOrdering;
 
const NE: TypeNe<[CmpOrdering], [MemOrdering]> = type_ne!([CmpOrdering], [MemOrdering]);
 
 
const N3: TypeNe<CmpOrdering, MemOrdering> = NE.unmap(SliceFn);
 
inj_type_fn!{
    struct SliceFn;
     
    impl<T> T => [T]
}
```

```rust
fn unmap<F>(self: Self, func: F) -> TypeNe<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>
```



## typewit::type_ne_::type_ne_::TypeNe::unproject

*Function*

Maps the type arguments of this `TypeNe`
by using the [reversed](crate::RevTypeFn) 
version of the `F` type-level function.
 
Use this function over [`unmap`](Self::unmap) 
if you want to specify the type of the passed in function explicitly.
 
# Example
 
```rust
use typewit::{TypeNe, inj_type_fn, type_ne};
 
const NE: TypeNe<Option<()>, Option<bool>> = type_ne!(Option<()>, Option<bool>);
 
const N3: TypeNe<(), bool> = NE.unproject::<OptionFn>();
 
inj_type_fn!{
    struct OptionFn;
     
    impl<T> T => Option<T>
}
```

```rust
fn unproject<F>(self: Self) -> TypeNe<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>
```



## typewit::type_ne_::type_ne_::TypeNe::with_fn

*Function*

Constructs a `TypeNe` by mapping from a 
`TypeNe<`[`LeftArg`]`, `[`RightArg`]`>` 
with an [injective type-level function](crate::InjTypeFn).
 
# Alternative
 
The [`type_ne`](macro@crate::type_ne) macro can be used as syntactic sugar 
for calling this constructor with a one-off type-level function.
 
# Example
 
```rust
use typewit::type_ne::{TypeNe, LeftArg, RightArg};
 
const NE: TypeNe<Option<String>, Vec<u16>> = TypeNe::with_fn(MakeNe::NEW);
 
typewit::inj_type_fn! {
    struct MakeNe<T, U>;
 
    impl LeftArg => Option<T>;
    impl RightArg => Vec<U>;
}
```

```rust
fn with_fn<F>(_func: F) -> TypeNe<CallInjFn<Invoke<F>, LeftArg>, CallInjFn<Invoke<F>, RightArg>>
```



