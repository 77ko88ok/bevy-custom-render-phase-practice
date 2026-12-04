**typewit > type_eq > type_eq_**

# Module: type_eq::type_eq_

## Contents

**Structs**

- [`TypeEq`](#typeeq) - Value-level proof that `L` is the same type as `R`

---

## typewit::type_eq::type_eq_::TypeEq

*Struct*

Value-level proof that `L` is the same type as `R`

This type can be used to prove that `L` and `R` are the same type,
because it can only be safely constructed with 
[`TypeEq::<L, L>::NEW`](#associatedconstant.NEW)(or [`new`](#method.new)),
where both type arguments are the same type.

This type is not too useful by itself, it becomes useful 
[when put inside of an enum](#polymorphic-branching).

 
`TypeEq<L, R>` uses the `L` type parameter as the more generic type by convention
(e.g: `TypeEq<T, char>`).
This only matters if you're using the type witness traits 
([`HasTypeWitness`](crate::HasTypeWitness), 
[`MakeTypeWitness`](crate::MakeTypeWitness), 
 [`TypeWitnessTypeArg`](crate::TypeWitnessTypeArg)) with `TypeEq`.

# Soundness
 
`TypeEq<L, R>` requires both type arguments to be the same type so that 
[projecting](Self::project) the type arguments results in the same type for 
both arguments.
 
Unsafely creating a `TypeEq<L, R>` where `L != R` allows
[transmuting between any two types](#arbitrary-transmute)
(that is bad).

# Examples
 
### Polymorphic branching
 
This example demonstrates how type witnesses can be used to 
choose between expressions of different types with a constant. 
 
```rust
use typewit::TypeEq;
 
const fn main() {
    assert!(matches!(choose!(0; b"a string", 2, panic!()), b"a string"));
 
    const UNO: u64 = 1;
    assert!(matches!(choose!(UNO; loop{}, [3, 5], true), [3, 5]));
 
    assert!(matches!(choose!(2 + 3; (), unreachable!(), ['5', '3']), ['5', '3']));
}
 
/// Evaluates the argument at position `$chosen % 3`, other arguments aren't evaluated.
/// 
/// The arguments can all be different types.
/// 
/// `$chosen` must be a `u64` constant.
#[macro_export]
macro_rules! choose {
    ($chosen:expr; $arg_0: expr, $arg_1: expr, $arg_2: expr) => {
        match Choice::<{$chosen % 3}>::VAL {
            // `te` (a `TypeEq<T, X>`) allows us to safely go between 
            // the type that the match returns (its `T` type argument)
            // and the type of `$arg_0` (its `X` type argument).
            Branch3::A(te) => {
                // `to_left` goes from `X` to `T`
                te.to_left($arg_0)
            }
            // same as the `A` branch, with a different type for the argument
            Branch3::B(te) => te.to_left($arg_1),
            // same as the `A` branch, with a different type for the argument
            Branch3::C(te) => te.to_left($arg_2),
        }
    }
}
 
// This is a type witness
pub enum Branch3<T, X, Y, Z> {
    // This variant requires `T == X`
    A(TypeEq<T, X>),
 
    // This variant requires `T == Y`
    B(TypeEq<T, Y>),
 
    // This variant requires `T == Z`
    C(TypeEq<T, Z>),
}
 
// Used to get different values of `Branch3` depending on `N`
pub trait Choice<const N: u64> {
    const VAL: Self;
}
 
impl<X, Y, Z> Choice<0> for Branch3<X, X, Y, Z> {
    // Because the first two type arguments of `Branch3` are `X`
    // (as required by the `TypeEq<T, X>` field in Branch3's type definition),
    // we can use `TypeEq::NEW` here.
    const VAL: Self = Self::A(TypeEq::NEW);
}
 
impl<X, Y, Z> Choice<1> for Branch3<Y, X, Y, Z> {
    const VAL: Self = Self::B(TypeEq::NEW);
}
 
impl<X, Y, Z> Choice<2> for Branch3<Z, X, Y, Z> {
    const VAL: Self = Self::C(TypeEq::NEW);
}
 
```
 

**Generic Parameters:**
- L
- R

**Tuple Struct**: `()`

**Methods:**

- `fn new<T>() -> TypeEq<T, T>` - Constructs a `TypeEq<T, T>`.
- `fn in_ref<'a>(self: Self) -> TypeEq<&'a L, &'a R>` - Converts a `TypeEq<L, R>` to `TypeEq<&L, &R>`
- `fn in_mut<'a>(self: Self) -> TypeEq<&'a  mut L, &'a  mut R>` - Converts a `TypeEq<L, R>` to `TypeEq<&mut L, &mut R>`
- `fn reachability_hint<T>(self: Self, val: T) -> T` - Hints to the compiler that a `TypeEq<L, R>`
- `fn to_right(self: Self, from: L) -> R` - A no-op cast from `L` to `R`.
- `fn to_left(self: Self, from: R) -> L` - A no-op cast from `R` to `L`.
- `fn zip<L1, R1>(self: TypeEq<L0, R0>, other: TypeEq<L1, R1>) -> TypeEq<(L0, L1), (R0, R1)>` - Combines this `TypeEq<L0, R0>` with a `TypeEq<L1, R1>`,
- `fn zip3<L1, R1, L2, R2>(self: TypeEq<L0, R0>, other1: TypeEq<L1, R1>, other2: TypeEq<L2, R2>) -> TypeEq<(L0, L1, L2), (R0, R1, R2)>` - Combines three `TypeEq<L*, R*>` to produce a
- `fn zip4<L1, R1, L2, R2, L3, R3>(self: TypeEq<L0, R0>, other1: TypeEq<L1, R1>, other2: TypeEq<L2, R2>, other3: TypeEq<L3, R3>) -> TypeEq<(L0, L1, L2, L3), (R0, R1, R2, R3)>` - Combines four `TypeEq<L*, R*>` to produce a
- `fn to_cmp(self: Self) -> crate::TypeCmp<L, R>` - Converts this `TypeEq` into a [`TypeCmp`](crate::TypeCmp)
- `fn flip(self: TypeEq<L, R>) -> TypeEq<R, L>` - Swaps the type parameters of this `TypeEq`
- `fn join<O>(self: TypeEq<L, R>, _other: TypeEq<R, O>) -> TypeEq<L, O>` - Joins this `TypeEq<L, R>` with a `TypeEq<R, O>`, producing a `TypeEq<L, O>`.
- `fn with_any() -> Option<Self>` - Constructs `TypeEq<L, R>` if `L == R`, otherwise returns None.
- `fn new_unchecked() -> TypeEq<L, R>` - Constructs a `TypeEq<L, R>`.
- `fn in_array<const UL, const UR>(self: Self, other: TypeEq<Usize<UL>, Usize<UR>>) -> TypeEq<[L; UL], [R; UR]>` - Combines `TypeEq<L, R>` and `TypeEq<Usize<UL>, Usize<UR>>`
- `fn map<F>(self: Self, func: F) -> TypeEq<CallFn<Invoke<F>, L>, CallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeEq`
- `fn project<F>(self: Self) -> TypeEq<CallFn<Invoke<F>, L>, CallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeEq`
- `fn unmap<F>(self: Self, func: F) -> TypeEq<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeEq`
- `fn unproject<F>(self: Self) -> TypeEq<UncallFn<Invoke<F>, L>, UncallFn<Invoke<F>, R>>` - Maps the type arguments of this `TypeEq`

**Traits:** TypeWitnessTypeArg, Copy, MakeTypeWitness, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, _: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, _state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, _: &Self) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, _: &Self) -> Ordering`



