**typewit > type_ne_ > type_ne_**

# Module: type_ne_::type_ne_

## Contents

**Structs**

- [`TypeNe`](#typene) - Value-level proof that `L` is a different type to `R`

---

## typewit::type_ne_::type_ne_::TypeNe

*Struct*

Value-level proof that `L` is a different type to `R`
 
The opposite of [`TypeEq`](crate::TypeEq).
 
# Example
 
```rust
use typewit::{const_marker::Usize, TypeNe};
 
assert_eq!(
    array_ref_chunks(&[3, 5, 8, 13, 21, 34, 55], AssertNotZero::V), 
    Chunks {chunks: vec![&[3, 5, 8], &[13, 21, 34]], tail: &[55]}
);
 
 
fn array_ref_chunks<T, const LEN: usize>(
    slice: &[T], 
    _not_zero: TypeNe<Usize<LEN>, Usize<0>>,
) -> Chunks<'_, T, LEN> {
    let mut chunks = slice.chunks_exact(LEN);
 
    Chunks {
        chunks: chunks.by_ref().map(|c| <&[T; LEN]>::try_from(c).unwrap()).collect(),
        tail: chunks.remainder(),
    }
}
 
#[derive(Debug, PartialEq, Eq)]
struct Chunks<'a, T, const LEN: usize> {
    chunks: Vec<&'a [T; LEN]>,
    tail: &'a [T],
}
 
struct AssertNotZero<const N: usize>;
 
impl<const N: usize> AssertNotZero<N> {
    const V: TypeNe<Usize<N>, Usize<0>> = Usize::<N>.equals(Usize::<0>).unwrap_ne();
}
 
```
 
If you attempt to pass `0` as the length of the array chunks,
you'll get this compile-time error:
```text
error[E0080]: evaluation of `main::_doctest_main_src_type_ne_rs_41_0::AssertNotZero::<0>::V` failed
  --> src/type_ne.rs:71:43
   |
33 |     const V: TypeNe<Usize<N>, Usize<0>> = Usize::<N>.equals(Usize::<0>).unwrap_ne();
   |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the evaluated program panicked at 'called `TypeCmp::unwrap_ne` on a `TypeEq` value', src/type_ne.rs:33:73
 
error[E0080]: erroneous constant used
 --> src/type_ne.rs:45:50
  |
7 |     array_ref_chunks(&[3, 5, 8, 13, 21, 34, 55], AssertNotZero::<0>::V), 
  |                                                  ^^^^^^^^^^^^^^^^^^^^^ referenced constant has errors
 
```

**Generic Parameters:**
- L
- R

**Tuple Struct**: `()`

**Methods:**

- `fn with_fn<F>(_func: F) -> TypeNe<CallInjFn<Invoke<F>, LeftArg>, CallInjFn<Invoke<F>, RightArg>>` - Constructs a `TypeNe` by mapping from a
- `fn map<F>(self: TypeNe<L, R>, _func: F) -> TypeNe<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeNe`
- `fn project<F>(self: TypeNe<L, R>) -> TypeNe<CallInjFn<Invoke<F>, L>, CallInjFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeNe`
- `fn unmap<F>(self: Self, func: F) -> TypeNe<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeNe`
- `fn unproject<F>(self: Self) -> TypeNe<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeNe`
- `fn map_to_arg<F, LA, RA>(self: TypeNe<L, R>, func: F) -> TypeNe<LA, RA>` - Maps the `L` and `R` arguments of this `TypeNe<L, R>`
- `fn project_to_arg<F, LA, RA>(self: TypeNe<L, R>) -> TypeNe<LA, RA>` - Maps the `L` and `R` arguments of this `TypeNe<L, R>`
- `fn in_ref<'a>(self: Self) -> TypeNe<&'a L, &'a R>` - Converts a `TypeNe<L, R>` to `TypeNe<&L, &R>`
- `fn in_mut<'a>(self: Self) -> TypeNe<&'a  mut L, &'a  mut R>` - Converts a `TypeNe<L, R>` to `TypeNe<&mut L, &mut R>`
- `fn new_unchecked() -> TypeNe<L, R>` - Constructs a `TypeNe<L, R>`.
- `fn with_any() -> Option<Self>` - Constructs `TypeNe<L, R>` if `L != R`, otherwise returns None.
- `fn to_cmp(self: Self) -> crate::TypeCmp<L, R>` - Converts this `TypeNe` into a [`TypeCmp`](crate::TypeCmp)
- `fn flip(self: TypeNe<L, R>) -> TypeNe<R, L>` - Swaps the type arguments of this `TypeNe`
- `fn join_left<J>(self: TypeNe<L, R>, _eq: TypeEq<J, L>) -> TypeNe<J, R>` - Joins a proof of `L != R` with a proof of `J == L`,
- `fn join_right<J>(self: TypeNe<L, R>, _eq: TypeEq<R, J>) -> TypeNe<L, J>` - Joins a proof of `L != R` with a proof of `R == J`,

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &Self) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, _: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, _state: & mut H)`



