**typewit > type_cmp > TypeCmp**

# Module: type_cmp::TypeCmp

## Contents

**Functions**

- [`map`](#map) - Maps the type arguments of this `TypeCmp`
- [`project`](#project) - Maps the type arguments of this `TypeCmp`
- [`unmap`](#unmap) - Maps the type arguments of this `TypeCmp`
- [`unproject`](#unproject) - Maps the type arguments of this `TypeCmp`

---

## typewit::type_cmp::TypeCmp::map

*Function*

Maps the type arguments of this `TypeCmp`
by using the `F` [injective type-level function](crate::InjTypeFn).
 
Use this function over [`project`](Self::project) 
if you want the type of the passed in function to be inferred.
 
# Example
 
```rust
use typewit::{TypeCmp, TypeEq, TypeNe, inj_type_fn, type_ne};
 
use std::num::Wrapping;
 
 
const EQ: TypeCmp<u8, u8> = TypeEq::NEW.to_cmp();
assert!(matches!(EQ.map(WrappingFn), TypeCmp::<Wrapping<u8>, Wrapping<u8>>::Eq(_)));
 
const NE: TypeCmp<i8, u8> = type_ne!(i8, u8).to_cmp();
assert!(matches!(NE.map(WrappingFn), TypeCmp::<Wrapping<i8>, Wrapping<u8>>::Ne(_)));
 
 
inj_type_fn!{
    struct WrappingFn;
 
    impl<T> T => Wrapping<T>
}
```

```rust
fn map<F>(self: TypeCmp<L, R>, func: F) -> TypeCmp<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>
```



## typewit::type_cmp::TypeCmp::project

*Function*

Maps the type arguments of this `TypeCmp`
by using the `F` [injective type-level function](crate::InjTypeFn).
 
Use this function over [`map`](Self::map) 
if you want to specify the type of the passed in function explicitly.
 
# Example
 
```rust
use typewit::{TypeCmp, TypeEq, TypeNe, inj_type_fn, type_ne};
 
use std::mem::ManuallyDrop as ManDrop;
 
 
const EQ: TypeCmp<u8, u8> = TypeEq::NEW.to_cmp();
assert!(matches!(EQ.project::<ManDropFn>(), TypeCmp::<ManDrop<u8>, ManDrop<u8>>::Eq(_)));
 
const NE: TypeCmp<i8, u8> = type_ne!(i8, u8).to_cmp();
assert!(matches!(NE.project::<ManDropFn>(), TypeCmp::<ManDrop<i8>, ManDrop<u8>>::Ne(_)));
 
 
inj_type_fn!{
    struct ManDropFn;
 
    impl<T> T => ManDrop<T>
}
```

```rust
fn project<F>(self: TypeCmp<L, R>) -> TypeCmp<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>
```



## typewit::type_cmp::TypeCmp::unmap

*Function*

Maps the type arguments of this `TypeCmp`
by using the [reversed](crate::RevTypeFn) 
version of the `F` type-level function.
 
Use this function over [`unproject`](Self::unproject) 
if you want the type of the passed in function to be inferred.
 
# Example
 
```rust
use typewit::{TypeCmp, TypeEq, TypeNe, inj_type_fn, type_ne};
 
use std::num::Wrapping;
 
 
const EQ: TypeCmp<Wrapping<u8>, Wrapping<u8>> = TypeEq::NEW.to_cmp();
 
assert!(matches!(EQ.unmap(WrappingFn), TypeCmp::<u8, u8>::Eq(_)));
 
const NE: TypeCmp<Wrapping<i8>, Wrapping<u8>> = 
    type_ne!(Wrapping<i8>, Wrapping<u8>).to_cmp();
 
assert!(matches!(NE.unmap(WrappingFn), TypeCmp::<i8, u8>::Ne(_)));
 
 
inj_type_fn!{
    struct WrappingFn;
 
    impl<T> T => Wrapping<T>
}
```

```rust
fn unmap<F>(self: Self, func: F) -> TypeCmp<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>
```



## typewit::type_cmp::TypeCmp::unproject

*Function*

Maps the type arguments of this `TypeCmp`
by using the [reversed](crate::RevTypeFn) 
version of the `F` type-level function.
 
Use this function over [`unmap`](Self::unmap) 
if you want to specify the type of the passed in function explicitly.
 
 
# Example
 
```rust
use typewit::{TypeCmp, TypeEq, TypeNe, inj_type_fn, type_ne};
 
use std::mem::MaybeUninit as MaybeUn;
 
 
const EQ: TypeCmp<MaybeUn<u8>, MaybeUn<u8>> = TypeEq::NEW.to_cmp();
 
assert!(matches!(EQ.unproject::<MaybeUnFn>(), TypeCmp::<u8, u8>::Eq(_)));
 
const NE: TypeCmp<MaybeUn<i8>, MaybeUn<u8>> = 
    type_ne!(MaybeUn<i8>, MaybeUn<u8>).to_cmp();
 
assert!(matches!(NE.unproject::<MaybeUnFn>(), TypeCmp::<i8, u8>::Ne(_)));
 
 
inj_type_fn!{
    struct MaybeUnFn;
 
    impl<T> T => MaybeUn<T>
}
```

```rust
fn unproject<F>(self: Self) -> TypeCmp<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>
```



