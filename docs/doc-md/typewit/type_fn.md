**typewit > type_fn**

# Module: type_fn

## Contents

**Structs**

- [`FnIdentity`](#fnidentity) - Type-level identity function
- [`GRef`](#gref) - Type-level function from `T` to `&'a T`
- [`GRefMut`](#grefmut) - Type-level function from `T` to `&'a mut T`
- [`Invoke`](#invoke) - Type-level function which implements `TypeFn` by delegating to `F` 

**Traits**

- [`TypeFn`](#typefn) - A function that operates purely on the level of types.

**Type Aliases**

- [`CallFn`](#callfn) - Calls the `F` [type-level function](TypeFn) with `T` as its argument.

---

## typewit::type_fn::CallFn

*Type Alias*: `<F as TypeFn>::Output`

Calls the `F` [type-level function](TypeFn) with `T` as its argument.
 
For `F:`[`InjTypeFn<T>`](crate::InjTypeFn), it's better to 
use [`CallInjFn`] instead of this type alias.
 
 
# Example
 
```rust
use typewit::CallFn;
use core::ops::Mul;
 
assert_eq!(mul(3u8, &5u8), 15u8);
 
fn mul<L, R>(l: L, r: R) -> CallFn<MulOutput<L>, R> 
where
    L: core::ops::Mul<R>
{
    l * r
}
 
// Declares `struct MulOutput<Lhs>`,
// a type-level function from `Rhs` to the return type of `Lhs * Rhs`.
typewit::type_fn! {
    struct MulOutput<Lhs>;

    impl<Rhs> Rhs => <Lhs as Mul<Rhs>>::Output
    where Lhs: core::ops::Mul<Rhs>
}
```
 



## typewit::type_fn::FnIdentity

*Struct*

Type-level identity function

**Unit Struct**

**Traits:** RevTypeFn, TypeFn



## typewit::type_fn::GRef

*Struct*

Type-level function from `T` to `&'a T`

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**


**Traits:** RevTypeFn, TypeFn



## typewit::type_fn::GRefMut

*Struct*

Type-level function from `T` to `&'a mut T`

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**


**Traits:** TypeFn, RevTypeFn



## typewit::type_fn::Invoke

*Struct*

Type-level function which implements `TypeFn` by delegating to `F` 
 
This is mostly a workaround to write `F: TypeFn<T>` bounds in Rust 1.57.0
(trait bounds in `const fn`s were stabilized in Rust 1.61.0).

Because `Foo<F>: Trait`-style bounds unintentionally work in 1.57.0,
this crate uses `Invoke<F>: TypeFn<T>` 
when the `"rust_1_61"` feature is disabled,
and `F: TypeFn<T>` when it is enabled.
 

**Generic Parameters:**
- F

**Tuple Struct**: `()`

**Methods:**


**Traits:** TypeFn, Copy, RevTypeFn

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## typewit::type_fn::TypeFn

*Trait*

A function that operates purely on the level of types.
 
These can be used in `typewit` to 
[map the type arguments of `TypeEq`](crate::TypeEq::project).
 
Type-level functions can also be declared with the 
[`type_fn`](macro@crate::type_fn) macro.
 
# Properties
 
These are properties about `TypeFn` implementors that users can rely on.
 
For any given `F: TypeFn<A> + TypeFn<B>` these hold:
 
1. If `A == B`, then `CallFn<F, A> == CallFn<F, B>`.
2. If `CallFn<F, A> != CallFn<F, B>`, then `A != B`. 
 
# Examples
 
### Manual Implementation
 
```rust
use typewit::{TypeFn, CallFn};
 
let string: CallFn<AddOutput<String>, &str> = "foo".to_string() +  ", bar";
let _: String = string;
assert_eq!(string, "foo, bar");
 
 
struct AddOutput<Lhs>(core::marker::PhantomData<Lhs>);
 
// This part is optional,
// only necessary to pass the function as a value, not just as a type.
impl<Lhs> AddOutput<Lhs> {
    const NEW: Self = Self(core::marker::PhantomData);
}
 
impl<Lhs, Rhs> TypeFn<Rhs> for AddOutput<Lhs>
where
    Lhs: core::ops::Add<Rhs>
{
    type Output = Lhs::Output;
}
```
 
### Macro-based Implementation
 
This example uses the [`type_fn`](macro@crate::type_fn) macro
to declare the type-level function,
and is otherwise equivalent to the manual one.
 
```rust
use typewit::CallFn;
 
let string: CallFn<AddOutput<String>, &str> = "foo".to_string() +  ", bar";
let _: String = string;
assert_eq!(string, "foo, bar");
 
typewit::type_fn! {
    struct AddOutput<Lhs>;
 
    impl<Rhs> Rhs => Lhs::Output
    where Lhs: core::ops::Add<Rhs>
}
```
 

**Methods:**

- `Output`: The return value of the function
- `TYPE_FN_ASSERTS`: Helper constant for adding asserts in the `TypeFn` impl;



