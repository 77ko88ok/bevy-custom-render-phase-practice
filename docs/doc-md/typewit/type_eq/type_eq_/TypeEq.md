**typewit > type_eq > type_eq_ > TypeEq**

# Module: type_eq::type_eq_::TypeEq

## Contents

**Functions**

- [`map`](#map) - Maps the type arguments of this `TypeEq`
- [`project`](#project) - Maps the type arguments of this `TypeEq`
- [`unmap`](#unmap) - Maps the type arguments of this `TypeEq`
- [`unproject`](#unproject) - Maps the type arguments of this `TypeEq`

---

## typewit::type_eq::type_eq_::TypeEq::map

*Function*

Maps the type arguments of this `TypeEq`
by using the `F` [type-level function](crate::type_fn::TypeFn).
 
Use this function over [`project`](Self::project) 
if you want the type of the passed in function to be inferred.

# Example
 
```rust
use typewit::{TypeEq, TypeFn};
 
assert_eq!(foo(TypeEq::NEW), (false, 5));
 
const fn foo<'a, T>(te: TypeEq<u32, T>) -> (bool, T) {
    // `GPair<bool>` maps `u32` to `(bool, u32)`
    //           and maps `T`   to `(bool, T)`
    let map_te: TypeEq<(bool, u32), (bool, T)> = te.map(GPair::<bool>::NEW); 
 
    // same as the above, but inferring `GPair`'s generic arguments.
    let _: TypeEq<(bool, u32), (bool, T)> = te.map(GPair::NEW); 
 
    map_te.to_right((false, 5u32))
}
 
// Declares `struct GPair<A>`, a type-level function from `B` to `(A, B)` 
typewit::type_fn! {
     struct GPair<A>;
 
     impl<B> B => (A, B)
} 
```
 

```rust
fn map<F>(self: Self, func: F) -> TypeEq<CallFn<Invoke<F>, L>, CallFn<Invoke<F>, R>>
```



## typewit::type_eq::type_eq_::TypeEq::project

*Function*

Maps the type arguments of this `TypeEq`
by using the `F` [type-level function](crate::type_fn::TypeFn).
 
Use this function over [`map`](Self::map) 
if you want to specify the type of the passed in function explicitly.
 
# Example
 
```rust
use typewit::{TypeEq, TypeFn};
 
assert_eq!(foo(TypeEq::NEW), vec![3u32, 5, 8]);
 
fn foo<T>(te: TypeEq<u32, T>) -> Vec<T> {
    let vec_te: TypeEq<Vec<u32>, Vec<T>> = te.project::<GVec>();
    vec_te.to_right(vec![3, 5, 8])
}
 
// Declares `GVec`, a type-level function from `T` to `Vec<T>`
typewit::type_fn!{
    struct GVec;
 
    impl<T> T => Vec<T>
}
 
```
 

```rust
fn project<F>(self: Self) -> TypeEq<CallFn<Invoke<F>, L>, CallFn<Invoke<F>, R>>
```



## typewit::type_eq::type_eq_::TypeEq::unmap

*Function*

Maps the type arguments of this `TypeEq`
by using the [reversed](crate::RevTypeFn) 
version of the `F` type-level function.
 
Use this function over [`unproject`](Self::unproject) 
if you want the type of the passed in function to be inferred.
 
# Example
 
```rust
use typewit::{TypeEq, UncallFn};
 
assert_eq!(first_int(&[3, 5, 8, 13], TypeEq::NEW), 3);
 
const fn first_int<T, const N: usize>(
    array: &[T; N],
    te_slice: TypeEq<[T], [u8]>,
) -> u8 {
    let te: TypeEq<T, u8> = te_slice.unmap(SliceFn);

    let te_ref: TypeEq<&T, &u8> = te.in_ref();

    *te_ref.to_right(&array[0])
}

typewit::inj_type_fn! {
    struct SliceFn;
 
    impl<T> T => [T]
}
```

```rust
fn unmap<F>(self: Self, func: F) -> TypeEq<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>
```



## typewit::type_eq::type_eq_::TypeEq::unproject

*Function*

Maps the type arguments of this `TypeEq`
by using the [reversed](crate::RevTypeFn) 
version of the `F` type-level function.
 
Use this function over [`unmap`](Self::unmap) 
if you want to specify the type of the passed in function explicitly.
 
# Example
 
```rust
use typewit::TypeEq;
use std::ops::{Range, RangeInclusive as RangeInc};
 
assert_eq!(usize_bounds(3..=5, TypeEq::NEW), (3, 5));
 
const fn usize_bounds<T>(
    range: RangeInc<T>,
    te_range: TypeEq<Range<T>, Range<usize>>,
) -> (usize, usize) {
    let te: TypeEq<T, usize> = te_range.unproject::<RangeFn>();
     
    let te_range_inc: TypeEq<RangeInc<T>, RangeInc<usize>> = te.project::<RangeIncFn>();
     
    let range: RangeInc<usize> = te_range_inc.to_right(range);
     
    (*range.start(), *range.end())
}
 
typewit::inj_type_fn! {
    struct RangeFn;
 
    impl<T> T => Range<T>
}
typewit::inj_type_fn! {
    struct RangeIncFn;
 
    impl<T> T => RangeInc<T>
}
```

```rust
fn unproject<F>(self: Self) -> TypeEq<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>
```



