**typewit**

# Module: typewit

## Contents

**Modules**

- [`const_marker`](#const_marker) - Marker types for passing constants as type arguments.
- [`type_fn`](#type_fn) - Type-level functions.
- [`type_ne`](#type_ne) - [`TypeNe`]-related items

**Macros**

- [`inj_type_fn`](#inj_type_fn) - Declares an
- [`polymatch`](#polymatch) - Match which expands top-level `|` patterns to multiple match arms.
- [`simple_type_witness`](#simple_type_witness) - Declares a [type witness](crate#what-are-type-witnesses) enum.
- [`type_fn`](#type_fn) - Declares a type-level function (struct that implements [`TypeFn`](crate::TypeFn))
- [`type_ne`](#type_ne) - Constructs a [`TypeNe`](crate::TypeNe)

---

## Module: const_marker

Marker types for passing constants as type arguments.
 
# Example
 
This example emulates specialization,
eliding a `.clone()` call when the created array is only one element long.
 
```rust
use typewit::{const_marker::Usize, TypeCmp, TypeEq};
 
let arr = [3u8, 5, 8];
 
assert_eq!(repeat(3), []);
assert_eq!(repeat(3), [3]);
assert_eq!(repeat(3), [3, 3]);
assert_eq!(repeat(3), [3, 3, 3]);
assert_eq!(repeat(3), [3, 3, 3, 3]);
 
 
fn repeat<T: Clone, const OUT: usize>(val: T) -> [T; OUT] {
    // `te_len` ìs a `TypeEq<Usize<OUT>, Usize<1>>`
    if let TypeCmp::Eq(te_len) = Usize::<OUT>.equals(Usize::<1>) {
        // This branch is ran when `OUT == 1`
        TypeEq::new::<T>()    // returns `TypeEq<T, T>`
            .in_array(te_len) // returns `TypeEq<[T; OUT], [T; 1]>`
            .to_left([val])   // goes from `[T; 1]` to `[T; OUT]`
    } else {
        // This branch is ran when `OUT != 1`
        [(); OUT].map(|_| val.clone())
    }
}
```
 
 



## typewit::inj_type_fn

*Declarative Macro*

Declares an
[injective type-level function](crate::type_fn::InjTypeFn)
 
This macro takes in the exact same syntax as the [`type_fn`] macro.
 
This macro generates the same items as the `type_fn` macro,
in addition to implementing [`RevTypeFn`], 
so that the function implements [`InjTypeFn`].
 
 
# Example
 
This macro is also demonstrated in 
`TypeNe::{`[`map`]`, `[`project`]`, `[`unmap`]`, `[`unproject`]`}`.
 
[`map`]: crate::TypeNe::map
[`project`]: crate::TypeNe::project
[`unmap`]: crate::TypeNe::unmap
[`unproject`]: crate::TypeNe::unproject
 
### Basic
 
```rust
use typewit::{CallFn, UncallFn, inj_type_fn};
 
// Calls the `ToSigned` function with `u64` as the argument.
let _: CallFn<ToSigned, u64> = 3i64;
 
// Gets the argument of the `ToSigned` function from the `i8` return value.
let _: UncallFn<ToSigned, i8> = 5u8;
 
inj_type_fn!{
    struct ToSigned;
 
    impl u128 => i128;
    impl u64 => i64;
    impl u32 => i32;
    impl u16 => i16;
    impl u8 => i8;
}
```
 
<details>
<summary>
<p>
 
the above `inj_type_fn` macro invocation roughly expands to this code
</p>
</summary>

```rust
struct ToSigned;
 
impl ToSigned {
    const NEW: Self = Self;
}
 
impl ::typewit::TypeFn<u128> for ToSigned {
    type Output = i128;
}
 
impl ::typewit::RevTypeFn<i128> for ToSigned {
    type Arg = u128;
}
 
impl ::typewit::TypeFn<u64> for ToSigned {
    type Output = i64;
}
 
impl ::typewit::RevTypeFn<i64> for ToSigned {
    type Arg = u64;
}
 
impl ::typewit::TypeFn<u32> for ToSigned {
    type Output = i32;
}
 
impl ::typewit::RevTypeFn<i32> for ToSigned {
    type Arg = u32;
}
 
impl ::typewit::TypeFn<u16> for ToSigned {
    type Output = i16;
}
 
impl ::typewit::RevTypeFn<i16> for ToSigned {
    type Arg = u16;
}
 
impl ::typewit::TypeFn<u8> for ToSigned {
    type Output = i8;
}
 
impl ::typewit::RevTypeFn<i8> for ToSigned {
    type Arg = u8;
}
```
</details>
 
[`type_fn`]: macro@crate::type_fn
[`TypeFn`]: crate::type_fn::TypeFn
[`InjTypeFn`]: crate::type_fn::InjTypeFn
[`RevTypeFn`]: crate::type_fn::RevTypeFn

```rust
macro_rules! inj_type_fn {
    ($($args:tt)*) => { ... };
}
```



## typewit::polymatch

*Declarative Macro*

Match which expands top-level `|` patterns to multiple match arms.
 
[**examples below**](#examples)
 
### Clarification
 
"top-level `|` patterns" means that the `|` is not inside some other pattern.
<br>E.g.: the pattern in `Foo(x) | Bar(x) => ` is a top-level `|` pattern.
<br>E.g.: the pattern in `(Foo(x) | Bar(x)) => ` is not a top-level `|` pattern, 
because the `|` is inside parentheses.
 
# Syntax
 
This uses a `macro_rules!`-like syntax for the parameters of this macro
 
```text
$matched_expression:expr;
    $( $(|)? $($or_pattern:pat_param)|+ $(if $match_guard:expr)? => $arm_expr:expr ),*
    $(,)? 
```
 
[**example demonstrating all of this syntax**](#full-syntax)
 
# Examples
 
### Basic
 
```rust
assert_eq!(debugify(Ok(3)), "3");
assert_eq!(debugify(Err("hello")), r#""hello""#);
 
fn debugify(res: Result<u32, &'static str>) -> String {
    typewit::polymatch! {res; 
        Ok(x) | Err(x) => format!("{:?}", x)
    }
}
```
 
The above invocation of `polymatch` expands to:
 
```rust
# assert_eq!(debugify(Ok(3)), "3");
# assert_eq!(debugify(Err("hello")), r#""hello""#);
# 
# fn debugify(res: Result<u32, &'static str>) -> String {
    match res {
        Ok(x) => format!("{:?}", x),
        Err(x) => format!("{:?}", x),
    }
# }
```
 
### Full syntax
 
Example that uses all of the syntax supported by this macro.
 
```rust
assert_eq!(bar(Foo::Byte(3)), 6);
assert_eq!(bar(Foo::Byte(9)), 18);
assert_eq!(bar(Foo::Byte(10)), 10);
 
assert_eq!(bar(Foo::U16(3)), 6);
assert_eq!(bar(Foo::U16(9)), 18);
assert_eq!(bar(Foo::U16(10)), 10);
 
assert_eq!(bar(Foo::U32(3)), 0);
 
assert_eq!(bar(Foo::Long(3)), 0);
 
enum Foo {
    Byte(u8),
    U16(u16),
    U32(u32),
    Long(u64),
}
 
const fn bar(foo: Foo) -> u64 {
    typewit::polymatch! {foo;
        // top-level  `|` patterns generate a match arm for every alternate pattern
        | Foo::Byte(x) 
        | Foo::U16(x) 
        if x < 10 
        => (x as u64) * 2,
 
        Foo::Byte(x) | Foo::U16(x) => { x as u64 }
 
        // `|` inside patterns behaves like in regular `match` expressions
        (Foo::U32(_) | Foo::Long(_)) => 0
    }
}
```
 
The above invocation of `polymatch` expands to:
```rust
# assert_eq!(bar(Foo::Byte(3)), 6);
# assert_eq!(bar(Foo::Byte(9)), 18);
# assert_eq!(bar(Foo::Byte(10)), 10);
# 
# assert_eq!(bar(Foo::U16(3)), 6);
# assert_eq!(bar(Foo::U16(9)), 18);
# assert_eq!(bar(Foo::U16(10)), 10);
# 
# assert_eq!(bar(Foo::U32(3)), 0);
# 
# assert_eq!(bar(Foo::Long(3)), 0);
# enum Foo {
#     Byte(u8),
#     U16(u16),
#     U32(u32),
#     Long(u64),
# }
# 
# const fn bar(foo: Foo) -> u64 {
    match foo {
        Foo::Byte(x) if x < 10  => (x as u64) * 2,
        Foo::U16(x) if x < 10  => (x as u64) * 2,
 
        Foo::Byte(x) => { x as u64 }
        Foo::U16(x) => { x as u64 }
 
        (Foo::U32(_) | Foo::Long(_)) => 0
    }
# }
```
 

```rust
macro_rules! polymatch {
    ($matching:expr; $($match_arms:tt)*) => { ... };
    ($($tt:tt)*) => { ... };
}
```



## typewit::simple_type_witness

*Declarative Macro*

Declares a [type witness](crate#what-are-type-witnesses) enum.
 
A [type witness](crate#what-are-type-witnesses) is an enum whose variants only have [`TypeEq`](crate::TypeEq) fields.
        Each variant requires the enum's type parameter to be a specific type.
    
 
[**examples below**](#examples)
 
# Generated items
 
This macro always generates:
 
- An enum with tuple variants, each of which has a single [`TypeEq`] field.
 
- Impls of [`Copy`] and [`Clone`] for the enum.
 
- An impl of [`TypeWitnessTypeArg`] for the enum.
 
- An impl of [`MakeTypeWitness`] for each variant of the enum.
 
Additional trait impls are generated when the [`derive(...)`](#derive) syntax is used.
 
# Derivation
 
These impls are generated if you opt into them with the [`derive(...)`](#derive) syntax:
 
- `Debug`
- `PartialEq`
- `Eq`
- `PartialOrd`
- `Ord`
- `Hash`
- `Equals`: pseudo-derive which is [explained below](#equals-derive)
 
As opposed to `#[derive(...))]`-generated implementations,
these impls don't require type parameters to implement the derived trait.
 
This macro always implements `Copy` and `Clone` for the declared type witness,
`derive(Copy, Clone)` does nothing.
 
### Equals derive
 
The `Equals` derive adds this method to the generated witness enum:
```rust
# enum WitnessEnum<T>{W(T)}
# impl<__Wit> WitnessEnum<__Wit> {
pub const fn equals<__Wit2>(
    self: WitnessEnum<__Wit>,
    other: WitnessEnum<__Wit2>,
) -> typewit::TypeCmp<__Wit, __Wit2>
# { unimplemented!() }
# }
```
([`TypeCmp<L, R>`](crate::TypeCmp) is a witness of whether 
`L` and `R` are the same or different types)
 
Limitations: this derive does not allow the type witness to: 
- have any generic parameters
  (aside from the implicitly declared `__Wit` type parameter)
- have a `where` clause
- have overriden generic arguments in the generated `MakeTypeWitness` impls
 
Examples:
- [basic usage](#equals-basic-example)
- [working around the limitations of this derive](#equals-workaround-example)
 
# Syntax
 
This macro takes an enum-like syntax:
```text
    $(#[$enum_meta:meta])*
    $(derive($($derive:ident),* $(,)?)))?
    $vis:vis enum $enum:ident $(<$($generics:generics_param),* $(,)?>)? 
    $(where $($where:where_predicate),* $(,)? )?
    {
        $(
            $(#[$variant_meta:meta])*
            $variant:ident $(<$($var_gen_args:generic_arg)*>)?
            // additional bounds for the MakeTypeWitness impl that constructs this variant.
            $(where $($vari_where:where_predicate)*)?
            // the type that this variant requires the 
            // implicit `__Wit` type parameter to be.
            = $witnessed_ty:ty
        ),*
        $(,)?
    }
```
 
<span id = "var_gen_args-param"></span> `<$($var_gen_args:generic_arg)*>`
(optional parameter)[(example usage)](#var_gen_args-example): 
this parameter overrides the generic arguments of the enum in its 
[`MakeTypeWitness`] implementation.
 
<span id = "derive"></span>
`derive($($derive:ident),* $(,)?)`(optional parameter)[(example)](#derive-example):
supports deriving the traits listed in the [derivation](#derivation) section
 
`#[cfg(...)]` attributes on variants are copied to their respective 
[`MakeTypeWitness`] impls.
 
Generic parameters support the `#[cfg(...)]` attribute, 
no other attribute is supported.
 
Defaults for generic parameters are only used 
as the default value of [`$var_gen_args`](#var_gen_args-param)
[(example usage)](#var_gen_args-example) .
 
<details>
<summary>
<b>Soft-deprecated older syntax</b>
</summary>
 
This macro originally required the following syntax,
which is soft-deprecated, and will be supported for the rest of `"1.*"` versions.
 
```text
    $(#[$enum_meta:meta])*
    // Allows deriving some traits without the bounds that 
    // standard derives add to type parameters.
    $(derive($($derive:ident),* $(,)?)))?
    $vis:vis enum $enum:ident $([$($generics:tt)*])? 
    // The where clause of the enum
    $(where[$($where:tt)*])?
    {
        $(
            $(#[$variant_meta:meta])*
            $variant:ident $([$($var_gen_args:tt)*])?
            // additional bounds for the MakeTypeWitness impl that constructs this variant.
            $(where[$($vari_where:tt)*])?
            // the type this variant requires the implicit `__Wit` type parameter to be.
            = $witnessed_ty:ty
        ),*
        $(,)?
    }
```
 
</details>
 
### Limitations
 
<span id = "const-parameter-limitation"></span>
When used in Rust versions prior to 1.59.0,
type witnesses declared with this macro cannot have const parameters,
because this macro always adds a `__Wit` type parameter after all generic parameters,
and those old versions don't allow type parameters after const parameters.
 
# Examples
 
### Basic
 
This example demonstrates a basic usage of this macro
 
```rust
use typewit::MakeTypeWitness;
 
assert_eq!(do_it(1), 1);
assert_eq!(do_it(2), 4);
assert_eq!(do_it(3), 9);
assert_eq!(do_it("foo"), 3);
assert_eq!(do_it("hello"), 5);
 
const fn do_it<'a, T>(arg: T) -> usize 
where
    Witness<'a, T>: MakeTypeWitness,
{
    match MakeTypeWitness::MAKE {
        // `te` is a `TypeEq<T, u8>`, `te.to_right(arg)` goes from `T` to `u8.`
        Witness::U8(te) => (te.to_right(arg) as usize).pow(2),

        // `te` is a `TypeEq<T, &'a str>`, `te.to_right(arg)` goes from `T` to `&'a str.`
        Witness::Str(te) => te.to_right(arg).len(),
    }
}
 
typewit::simple_type_witness! {
    // Declares an `enum Witness<'a, __Wit>`,
    // the `__Wit` type parameter is added after all generics.
    enum Witness<'a> {
        // This variant requires `__Wit == u8`
        U8 = u8,
        // This variant requires `__Wit == &'a str`
        Str = &'a str,
    }
}
```
the above invocation of `simple_type_witness` effectively generates this code:
```rust
enum Witness<'a, __Wit> {
    U8(typewit::TypeEq<__Wit, u8>),
    Str(typewit::TypeEq<__Wit, &'a str>),
}
impl<'a, __Wit> typewit::TypeWitnessTypeArg for Witness<'a, __Wit> {
    type Arg = __Wit;
}
impl<'a> typewit::MakeTypeWitness for Witness<'a, u8> {
    const MAKE: Self = Self::U8(typewit::TypeEq::NEW);
}
impl<'a> typewit::MakeTypeWitness for Witness<'a, &'a str> {
    const MAKE: Self = Self::Str(typewit::TypeEq::NEW);
}
```
(consult the [generated items] section for all the generated impls)
 
### where clauses 
 
This example demonstrates a variant with a where clause.
```rust
# use std::fmt::Debug;
typewit::simple_type_witness! {
    // Declares an `enum Witness<'a, T, __Wit>`,
    // the `__Wit` type parameter is added after all generics.
    #[non_exhaustive]
    enum Witness<'a, T: 'a>
    where 
        T: 'a + Debug
    {
        // This variant requires `__Wit == T`.
        // The `MakeTypeWitness` impl for this variant also requires `T: Copy`.
        #[cfg(feature = "foo")]
        Value where T: Copy = T,

        // This variant requires `__Wit == &'a T`
        Ref = &'a T,
    }
}
```
the above invocation of `simple_type_witness` effectively generates this code:
```rust
# use core::fmt::Debug;
# 
#[non_exhaustive]
enum Witness<'a, T: 'a, __Wit: ?Sized>
where
    T: 'a + Debug,
{
    #[cfg(feature = "foo")]
    Value(typewit::TypeEq<__Wit, T>),
 
    Ref(typewit::TypeEq<__Wit, &'a T>),
}
 
impl<'a, T: 'a, __Wit: ?Sized> typewit::TypeWitnessTypeArg for Witness<'a, T, __Wit>
where
    T: 'a + Debug,
{
    type Arg = __Wit;
}
 
#[cfg(feature = "foo")]
impl<'a, T: 'a> typewit::MakeTypeWitness for Witness<'a, T, T>
where
    T: 'a + Debug + Copy,
{
    const MAKE: Self = Self::Value(typewit::TypeEq::NEW);
}
 
impl<'a, T: 'a> typewit::MakeTypeWitness for Witness<'a, T, &'a T>
where
    T: 'a + Debug,
{
    const MAKE: Self = Self::Ref(typewit::TypeEq::NEW);
}
```
(consult the [generated items] section for all the generated impls)
 
<span id = "var_gen_args-example"></span>
### `$var_gen_args` parameter
 
This example shows what the `$var_gen_args` parameter does,
as well as how generic parameter defaults relate to it.
 
([this example requires Rust 1.59.0](#const-parameter-limitation))
 
```ignore
typewit::simple_type_witness! {
    // Declares an `enum Foo<T, const N: usize, __Wit>`,
    // the `__Wit` type parameter is added after all generics.
    //
    // The defaults for generic parameters are only used 
    // as the default value of the generic arguments of variants.
    enum Foo<T = i8, const N: usize = 1234> {
        // This variant requires `__Wit == u64`.
        // 
        // The `<(), 3>` here
        // replaces `impl<T, const N: usize> MakeTypeWitness for Foo<T, N, u64>`
        // with     `impl                    MakeTypeWitness for Foo<(), 3, u64>`.
        // Using `<(), 3>` allows the  `T` and `N` type parameters to be inferred
        // when the `MakeTypeWitness` impl for `Foo<_, _, u64>` is used.
        U64<(), 3> = u64,
        // This variant requires `__Wit == bool`.
        // 
        // The `<>` here uses the defaults for the generic arguments to 
        // replace `impl<T, const N: usize> MakeTypeWitness for Foo<T, N, bool>`
        // with    `impl                    MakeTypeWitness for Foo<i8, 1234, bool>`.
        Bool<> = bool,
        // This variant requires `__Wit == [T; N]`.
        Array = [T; N],
    }
}
```
the above effectively expands to this:
```ignore
enum Foo<T, const N: usize, __Wit: ?Sized> {
    U64(typewit::TypeEq<__Wit, u64>),
    Bool(typewit::TypeEq<__Wit, bool>),
    Array(typewit::TypeEq<__Wit, [T; N]>),
}
impl<T, const N: usize, __Wit: ?Sized> typewit::TypeWitnessTypeArg for Foo<T, N, __Wit> {
    type Arg = __Wit;
}
impl typewit::MakeTypeWitness for Foo<(), 3, u64> {
    const MAKE: Self = Self::U64(typewit::TypeEq::NEW);
}
impl typewit::MakeTypeWitness for Foo<i8, 1234, bool> {
    const MAKE: Self = Self::Bool(typewit::TypeEq::NEW);
}
impl<T, const N: usize> typewit::MakeTypeWitness for Foo<T, N, [T; N]> {
    const MAKE: Self = Self::Array(typewit::TypeEq::NEW);
}
```
(consult the [generated items] section for all the generated impls)
 
<span id = "derive-example"></span>
### Derives
 
This example demonstrates derivation of all the supported traits 
using the `derive(...)` syntax (as opposed to the `#[derive(...)]` attribute).
 
```rust
use typewit::{MakeTypeWitness, TypeEq};
 
struct NoImpls;

assert_eq!(Witness::<u8>::MAKE, Witness::<u8>::MAKE);
 
// Witness doesn't require its type parameters to impl any traits in its derives.
// The standard derives require that type parameters impl the derived trait,
// so this comparison wouldn't work (because `NoImpls` doesn't impl `PartialEq`).
assert_eq!(Witness::<NoImpls>::MAKE, Witness::NoImp(TypeEq::NEW));
 
typewit::simple_type_witness! {
    // Declares an `enum Witness<__Wit>`,
    // the `__Wit` type parameter is added after all generics.
    derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Equals)
    enum Witness {
        U8 = u8,
        NoImp = NoImpls,
    }
}
```
 
<span id = "equals-basic-example"></span>
### Deriving `Equals`
 
This example demonstrates basic usage of the [`Equals` derive](#equals-derive)
 
```rust
use typewit::{MakeTypeWitness, TypeCmp};
 
const _: () = {
    let u8_wit: Witness<u8> = Witness::MAKE;
    let u16_wit: Witness<u16> = Witness::MAKE;
    let string_wit: Witness<String> = Witness::MAKE;
 
    assert!(matches!(u8_wit.equals(u8_wit), TypeCmp::Eq(_)));
    assert!(matches!(u8_wit.equals(u16_wit), TypeCmp::Ne(_)));
    assert!(matches!(u8_wit.equals(string_wit), TypeCmp::Ne(_)));
 
    assert!(matches!(u16_wit.equals(u8_wit), TypeCmp::Ne(_)));
    assert!(matches!(u16_wit.equals(u16_wit), TypeCmp::Eq(_)));
    assert!(matches!(u16_wit.equals(string_wit), TypeCmp::Ne(_)));
 
    assert!(matches!(string_wit.equals(u8_wit), TypeCmp::Ne(_)));
    assert!(matches!(string_wit.equals(u16_wit), TypeCmp::Ne(_)));
    assert!(matches!(string_wit.equals(string_wit), TypeCmp::Eq(_)));
};
 
typewit::simple_type_witness! {
    // Declares an `enum Witness<__Wit>`,
    // the `__Wit` type parameter is added after all generics.
    derive(Equals)
    enum Witness {
        U8 = u8,
        U16 = u16,
        String = String,
    }
}
```
<span id = "equals-workaround-example"></span>
### Working around `Equals` limitations
 
This example demonstrates how you can work around the "no generics, no where clause"
limitation of the [`Equals` derive](#equals-derive) to implement a generic function
that coerces equal types into arrays.
 
note: The reason `simple_type_witness` does not do this implicitly is due to:
- the possibility of panics when there's variants with the same witnessed type
- the need for additional bounds on the `equals` method
- having to decide how to handle compatibility of witnesses with unequal generic arguments.
 
(this example requires Rust 1.61.0 due to use of trait bounds in const fns)
 
```ignore
use typewit::{HasTypeWitness, MakeTypeWitness, TypeCmp};
 
 
// Cannot avoid having to specify the first generic arg here, 
// because defaulting the `MakeTypeWitness` impl for `TypeWitness` over `u8` and `&str` 
// (which would make the first argument of `pair_to_array` inferrable)
// makes their witnesses incompatible types with the witness for `&[T]` 
// when they're passed to the `TypeWitness::equals` method.
assert_eq!(pair_to_array::<(), _, _>(3, 5), Ok([3, 5]));
assert_eq!(pair_to_array::<(), _, _>("hello", "world"), Ok(["hello", "world"]));
assert_eq!(pair_to_array(&[3u8, 5][..], &[8, 13][..]), Ok([&[3, 5][..], &[8, 13]]));
 
assert_eq!(pair_to_array::<(), _, _>("hello", 10), Err(("hello", 10)));
assert_eq!(pair_to_array(&[3u8, 5][..], 10), Err((&[3u8, 5][..], 10)));
 
 
pub const fn pair_to_array<'a, T: 'a, A, B>(foo: A, bar: B) -> Result<[A; 2], (A, B)>
where
    A: Type<'a, T>,
    B: Type<'a, T>,
{
    // calls `TypeWitness::equals`
    match A::WITNESS.equals(B::WITNESS) {
        // te: TypeEq<A, B>, a value-level proof that A == B
        TypeCmp::Eq(te) => {
            // `te.to_left(bar)` here coerces `bar` from `B` to `A`
            Ok([foo, te.to_left(bar)])
        }
        // _ne: TypeNe<A, B>, a value-level proof that A != B
        TypeCmp::Ne(_ne) => Err((foo, bar)),
    }
}
 
impl<'a, T, Wit: HasTypeKind> TypeWitness<'a, T, Wit> {
    /// Compares `Wit` and Wit2` for equality, 
    /// returning a proof of their (in)equality.
    pub const fn equals<Wit2: HasTypeKind>(
        self, 
        other: TypeWitness<'a, T, Wit2>,
    ) -> TypeCmp<Wit, Wit2> {
        match (self, other) {
            // `Wit == u8` and `Wit2 == u8`, therefore Wit == Wit2
            (TypeWitness::U8(l_te), TypeWitness::U8(r_te)) => {
                l_te.join(r_te.flip()).to_cmp()
            }
            // `Wit == &'a str` and `Wit2 == &'a str`, therefore Wit == Wit2
            (TypeWitness::Str(l_te), TypeWitness::Str(r_te)) => {
                l_te.join(r_te.flip()).to_cmp()
            }
            // `Wit == &'a [T]` and `Wit2 == &'a [T]`, therefore Wit == Wit2
            (TypeWitness::Slice(l_te), TypeWitness::Slice(r_te)) => {
                l_te.join(r_te.flip()).to_cmp()
            }
            // the witnesses aren't the same variant, so they're different types
            // (requires the witness to be declared with never-overlapping variants)
            // 
            // using this instead of a blanket `_ => ` pattern because, 
            // with a `_` pattern, adding more variants would run this branch,
            // causing a panic when those types are compared to themselves.
            |(TypeWitness::U8(_), _)
            |(TypeWitness::Str(_), _)
            |(TypeWitness::Slice(_), _)
            => {
                // Compares the `HasTypeKind::Kind` assoc types of `Wit` and `Wit2` 
                // with `.equals()`, unwraps into a proof of `Wit::Kind != Wit2::Kind`,
                // then maps that proof to one of `Wit != Wit2`.
                // 
                // caveat: if any of the variants holds a type witness with the same 
                //         `HasTypeKind::Kind` as another,
                //         then comparing those variants will cause `unwrap_ne` to panic,
                Wit::KIND_WITNESS.equals(Wit2::KIND_WITNESS)
                    .unwrap_ne()
                    .map_to_arg(TypeKindFn) // maps from kind to type
                    .to_cmp()
            }
        }
    }
}
 
typewit::simple_type_witness! {
    // Declares an `enum TypeWitness<'a, T: 'a, __Wit>`,
    // the `__Wit` type parameter is added after all generics.
    pub enum TypeWitness<'a, T: 'a> {
        U8 = u8,
        Str = &'a str,
        Slice = &'a [T],
    }
}
 
 
// emulates trait alias for `HasTypeKind + HasTypeWitness<TypeWitness<'a, T, Self>>`
pub trait Type<'a, T: 'a>: HasTypeKind + HasTypeWitness<TypeWitness<'a, T, Self>> {}
 
impl<'a, T: 'a, Self_> Type<'a, T> for Self_
where
    Self_: HasTypeKind + HasTypeWitness<TypeWitness<'a, T, Self>>
{}
 
// Giving each type an associated kind, kinds have their own type witness.
pub trait HasTypeKind {
    type Kind: HasTypeWitness<KindWitness<Self::Kind>>;
 
    // helper for getting the type witness of the `Kind` associated type
    const KIND_WITNESS: KindWitness<Self::Kind> = <Self::Kind>::WITNESS;
}
 
// defining a type-level function from a type to its associated kind,
// used by `.map_to_arg` above to do the inverse (going from kind to type).
typewit::type_fn!{
    struct TypeKindFn;
 
    impl<This: HasTypeKind> This => This::Kind
}
 
pub struct U8Kind;
impl HasTypeKind for u8 {
    type Kind = U8Kind;
}
 
pub struct StrKind;
impl HasTypeKind for &str {
    type Kind = StrKind;
}
 
pub struct SliceKind;
impl<T> HasTypeKind for &[T] {
    type Kind = SliceKind;
}
 
typewit::simple_type_witness! {
    // Declares an `enum KindWitness<__Wit>`, type witness for the kinds
    derive(Equals)
    pub enum KindWitness {
        U8 = U8Kind,
        Str = StrKind,
        Slice = SliceKind,
    }
}
 
```
 
[`TypeEq`]: crate::TypeEq
[`TypeWitnessTypeArg`]: crate::TypeWitnessTypeArg
[`MakeTypeWitness`]: crate::MakeTypeWitness
[generated items]: #generated-items

```rust
macro_rules! simple_type_witness {
    (
        $(#[$enum_meta:meta])*
        $(derive($($derive:ident),* $(,)?))?
        $(pub $(($($pub:tt)*))?)? 
        enum $enum:ident $($rem:tt)*
    ) => { ... };
}
```



## typewit::type_fn

*Declarative Macro*

Declares a type-level function (struct that implements [`TypeFn`](crate::TypeFn))
 
[**examples below**](#examples)
 
# Syntax
 
This section uses a `macro_rules!`-like syntax for 
the parameters that `type_fn` takes
```text
$(#[$attrs:meta])*
$vis:vis struct $struct_name:ident $(< $struct_generics:generic_params >)?
$( where $struct_where_predicates:where_predicates  )?;
 
$(
    $(#[$impl_attrs:meta])*
    impl $(<$fn_generics:generic_params>)? $argument_type:ty => $return_type:ty
    $( where $fn_where_predicates:where_predicates  )?
);+
 
$(;)?
```
 
`:where_predicates` is a sequence of constraints.
e.g: `T: Foo, 'a: 'b, U: 'b`.
 
`:generic_params` is a list of generic parameter declarations.
e.g: `'a, T, #[cfg(feature = "hi")] U, const N: usize`.
 
Generic parameters support the `#[cfg(...)]` attribute, 
no other attribute is supported.
 
# Generated code 
 
This macro generates:
 
- The struct declaration passed to the macro
 
- A `NEW` associated constant for constructing the struct
 
- Impls of [`TypeFn`] for the generated struct corresponding to 
each `... => ...` argument.
 
If the struct has any lifetime or type parameters
(even if disabled by `#[cfg(...)]` attributes), 
it has a private field,
and requires using its `NEW` associated constant to be instantiated.
If it has no type or lifetime parameters, the struct is a unit struct.
 
# Examples
 
This macro is also demonstrated in [`TypeEq::project`], [`TypeEq::map`],
and the [Indexing polymorphism](crate#example-uses-type-fn) root module example.
 
### Basic
 
```rust
use typewit::CallFn;
 
let item: CallFn<FnIterItem, Vec<&'static str>> = "hello";
let _: &'static str = item;
assert_eq!(item, "hello");
 
// Declares `struct FnIterItem`,
// a type-level function from `I` to `<I as IntoIterator>::Item`
typewit::type_fn!{
    struct FnIterItem;
 
    impl<I: IntoIterator> I => I::Item
}
```
 
### All syntax
 
Demonstrates all the syntax that this macro accepts and what it expands into:
 
```ignore
typewit::type_fn! {
    /// Hello
    pub struct Foo<'a, T: IntoIterator = Vec<u8>, #[cfg(any())] const N: usize = 3>
    where T: Clone;
     
    /// docs for impl
    #[cfg(all())]
    impl<'b: 'a, U, #[cfg(all())] const M: usize> 
        [&'b U; M] => ([&'b U; M], T::IntoIter)
    where 
        U: 'static,
        u32: From<U>;
 
    /// docs for another impl
    impl () => T::Item
}
```
the above macro invocation generates code equivalent to this:
```ignore
use typewit::TypeFn;
 
use core::marker::PhantomData;
 
/// Hello
// The `const N: usize = 3` param is removed by the `#[cfg(any()))]` attribute
pub struct Foo<'a, T: IntoIterator = Vec<u8>>(
    PhantomData<(&'a (), fn() -> T)>
) where T: Clone;
 
impl<'a, T: IntoIterator> Foo<'a, T>
where
    T: Clone,
{
    pub const NEW: Self = Self(PhantomData);
}
 
/// docs for impl
#[cfg(all())]
impl<'a, 'b: 'a, U, T: IntoIterator, #[cfg(all())] const M: usize> 
    TypeFn<[&'b U; M]> 
for Foo<'a, T>
where
    T: Clone,
    U: 'static,
    u32: From<U>
{
    type Output = ([&'b U; M], T::IntoIter);
}
 
/// docs for another impl
impl<'a, T: IntoIterator> TypeFn<()> for Foo<'a, T>
where
    T: Clone,
{
    type Output = T::Item;
}
 
```
 
[`TypeFn`]: crate::TypeFn
[`TypeEq::project`]: crate::TypeEq::project
[`TypeEq::map`]: crate::TypeEq::map

```rust
macro_rules! type_fn {
    ($($args:tt)*) => { ... };
}
```



## Module: type_fn

Type-level functions.
 
Type-level functions come in two flavors: 
[injective](#injective), and [non-injective](#non-injective)
 
 
# Injective
 
An injective function is any function `f` for which `a != b` implies `f(a) != f(b)`.
<br>(For both injective and non-injective functions, `f(a) != f(b)` implies `a != b`)
 
The [`InjTypeFn`] trait encodes injective type-level functions,
requiring the type to implement both [`TypeFn`] and [`RevTypeFn`].
 
 
### Example: injective function

```rust
# use typewit::CallInjFn;
#
typewit::inj_type_fn!{
    struct Upcast;
     
    impl u8 => u16;
    impl u16 => u32;
    impl u32 => u64;
    impl u64 => u128;
}
let _: CallInjFn<Upcast, u8> = 3u16;
let _: CallInjFn<Upcast, u16> = 5u32;
```
 
Because `Upcast` is injective, 
it is possible to query the argument from the returned value:
 
```rust
# use typewit::UncallFn;
#
let _: UncallFn<Upcast, u16> = 3u8;
let _: UncallFn<Upcast, u128> = 5u64;
# 
# typewit::inj_type_fn!{
#     struct Upcast;
#     
#     impl u8 => u16;
#     impl u16 => u32;
#     impl u32 => u64;
#     impl u64 => u128;
# }
```
 
# Non-injective
 
The [`TypeFn`] trait allows implementors to be non-injective.

### Example: non-injective function

```rust
typewit::type_fn!{
    struct Bar;
     
    impl<T> Vec<T> => T;
    impl<T> Box<T> => T;
}
```
`Bar` is *non*-injective because it maps both `Vec<T>` and `Box<T>` to `T`.
 
 
[`TypeFn`]: crate::type_fn::TypeFn
[`CallFn`]: crate::type_fn::CallFn
 



## typewit::type_ne

*Declarative Macro*

Constructs a [`TypeNe`](crate::TypeNe)
of types that are statically known to be different.
 
This macro is syntactic sugar for calling 
[`TypeNe::with_fn`](crate::TypeNe::with_fn) with a private 
[`InjTypeFn`](crate::InjTypeFn) implementor.
 
# Syntax 
 
This macro takes this syntax:
 
```text
$( < $($generic_param:generic_param),* $(,)? > )?  $left_type:ty, $right_type:ty
$(where $($where_cause:tt)*)?
```
 
# Limitations
 
This macro can't use generic parameters from the surrounding scope,
they must be redeclared within the macro to be used.
 
# Example
 
```rust
use typewit::TypeNe;
 
const _: TypeNe<u8, (u8,)> = foo();
 
const fn foo<T>() -> TypeNe<T, (T,)> 
where
    (T,): Copy,
{
    typewit::type_ne!{
        <X>  X, (X,) 
        where (X,): Copy
    }
}
 
 
```

```rust
macro_rules! type_ne {
    (< $($generics:tt)* ) => { ... };
    ($left_ty:ty, $($rem:tt)*) => { ... };
    ($($rem:tt)*) => { ... };
}
```



## Module: type_ne

[`TypeNe`]-related items



