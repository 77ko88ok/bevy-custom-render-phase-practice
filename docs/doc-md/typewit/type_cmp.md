**typewit > type_cmp**

# Module: type_cmp

## Contents

**Enums**

- [`TypeCmp`](#typecmp) - A witness of whether its `L` and `R` type parameters are the same or different types.

---

## typewit::type_cmp::TypeCmp

*Enum*

A witness of whether its `L` and `R` type parameters are the same or different types.
 
# Example
 
### Custom array creation
 
(this example requires Rust 1.63.0, because of [`core::array::from_fn`]).
 
```ignore
use typewit::{const_marker::Usize, TypeCmp, TypeEq, TypeNe};
 
let empty: [String; 0] = [];
assert_eq!(ArrayMaker::<String, 0>::empty().make(), empty);
 
assert_eq!(ArrayMaker::<u8, 2>::defaulted().make(), [0u8, 0u8]);
 
assert_eq!(ArrayMaker::with(|i| i.pow(2)).make(), [0usize, 1, 4, 9]);
 
 
enum ArrayMaker<T, const LEN: usize> {
    NonEmpty(fn(usize) -> T, TypeNe<[T; LEN], [T; 0]>),
    Empty(TypeEq<[T; LEN], [T; 0]>),
}
 
impl<T, const LEN: usize> ArrayMaker<T, LEN> {
    pub fn make(self) -> [T; LEN] {
        match self {
            ArrayMaker::NonEmpty(func, _) => std::array::from_fn(func),
            ArrayMaker::Empty(te) => te.to_left([]),
        }
    }
 
    pub const fn defaulted() -> Self 
    where
        T: Default
    {
        Self::with(|_| Default::default())
    }
 
    pub const fn with(func: fn(usize) -> T) -> Self {
        match  Usize::<LEN>.equals(Usize::<0>) // : TypeCmp<Usize<LEN>, Usize<0>>
            .project::<ArrayFn<T>>() // : TypeCmp<[T; LEN], [T; 0]>
        {
            TypeCmp::Ne(ne) => ArrayMaker::NonEmpty(func, ne),
            TypeCmp::Eq(eq) => ArrayMaker::Empty(eq),
        }
    }
}
 
impl<T> ArrayMaker<T, 0> {
    pub const fn empty() -> Self {
        Self::Empty(TypeEq::NEW)
    }
}
 
impl<T, const LEN: usize> Copy for ArrayMaker<T, LEN> {}
 
impl<T, const LEN: usize> Clone for ArrayMaker<T, LEN> {
    fn clone(&self) -> Self { *self }
}
 
typewit::inj_type_fn! {
    // Declares `struct ArrayFn`, which implements `InjTypeFn<Usize<LEN>>`:
    // an injective type-level function from `Usize<LEN>` to `[T; LEN]`
    struct ArrayFn<T>;
    impl<const LEN: usize> Usize<LEN> => [T; LEN]
}
```

**Generic Parameters:**
- L
- R

**Variants:**
- `Eq(crate::TypeEq<L, R>)` - proof of `L == R`
- `Ne(crate::TypeNe<L, R>)` - proof of `L != R`

**Methods:**

- `fn with_any() -> Self` - Constructs a `TypeCmp<L, R>` by comparing the `L` and `R` types for equality.
- `fn flip(self: Self) -> TypeCmp<R, L>` - Swaps the type arguments of this `TypeCmp`
- `fn join_left<Q>(self: Self, left: TypeEq<Q, L>) -> TypeCmp<Q, R>` - Joins this `TypeCmp<L, R>` with a `TypeEq<Q, L>`, producing a `TypeCmp<Q, R>`.
- `fn join_right<Q>(self: Self, right: TypeEq<R, Q>) -> TypeCmp<L, Q>` - Joins this `TypeCmp<L, R>` with a `TypeEq<R, Q>`, producing a `TypeCmp<L, Q>`.
- `fn eq(self: Self) -> Option<TypeEq<L, R>>` - Converts this `TypeCmp<L, R>` into an `Option<TypeEq<L, R>>`.
- `fn ne(self: Self) -> Option<TypeNe<L, R>>` - Converts this `TypeCmp<L, R>` into an `Option<TypeNe<L, R>>`.
- `fn is_eq(self: Self) -> bool` - Returns whether this `TypeCmp` is a `TypeCmp::Eq`.
- `fn is_ne(self: Self) -> bool` - Returns whether this `TypeCmp` is a `TypeCmp::Ne`.
- `fn unwrap_eq(self: Self) -> TypeEq<L, R>` - Returns the contained `TypeEq`
- `fn expect_eq(self: Self, msg: &str) -> TypeEq<L, R>` - Returns the contained `TypeEq`
- `fn unwrap_ne(self: Self) -> TypeNe<L, R>` - Returns the contained `TypeNe`
- `fn expect_ne(self: Self, msg: &str) -> TypeNe<L, R>` - Returns the contained `TypeNe`
- `fn map<F>(self: TypeCmp<L, R>, func: F) -> TypeCmp<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeCmp`
- `fn project<F>(self: TypeCmp<L, R>) -> TypeCmp<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeCmp`
- `fn unmap<F>(self: Self, func: F) -> TypeCmp<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeCmp`
- `fn unproject<F>(self: Self) -> TypeCmp<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeCmp`
- `fn in_ref<'a>(self: Self) -> TypeCmp<&'a L, &'a R>` - Converts a `TypeCmp<L, R>` to `TypeCmp<&L, &R>`
- `fn in_mut<'a>(self: Self) -> TypeCmp<&'a  mut L, &'a  mut R>` - Converts a `TypeCmp<L, R>` to `TypeCmp<&mut L, &mut R>`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



