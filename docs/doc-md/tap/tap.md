**tap > tap**

# Module: tap

## Contents

**Traits**

- [`Tap`](#tap) -  Point-free value inspection and modification.
- [`TapFallible`](#tapfallible) -  Fallible tapping, conditional on the optional success of an expression.
- [`TapOptional`](#tapoptional) -  Optional tapping, conditional on the optional presence of a value.

---

## tap::tap::Tap

*Trait*

 Point-free value inspection and modification.

This trait provides methods that permit viewing the value of an expression
without requiring a new `let` binding or any other alterations to the original
code other than insertion of the `.tap()` call.

The methods in this trait do not perform any view conversions on the value they
receive; it is borrowed and passed directly to the effect argument.

**Methods:**

- `tap`: Immutable access to a value.
- `tap_mut`: Mutable access to a value.
- `tap_borrow`: Immutable access to the `Borrow<B>` of a value.
- `tap_borrow_mut`: Mutable access to the `BorrowMut<B>` of a value.
- `tap_ref`: Immutable access to the `AsRef<R>` view of a value.
- `tap_ref_mut`: Mutable access to the `AsMut<R>` view of a value.
- `tap_deref`: Immutable access to the `Deref::Target` of a value.
- `tap_deref_mut`: Mutable access to the `Deref::Target` of a value.
- `tap_dbg`: Calls `.tap()` only in debug builds, and is erased in release builds.
- `tap_mut_dbg`: Calls `.tap_mut()` only in debug builds, and is erased in release
- `tap_borrow_dbg`: Calls `.tap_borrow()` only in debug builds, and is erased in release
- `tap_borrow_mut_dbg`: Calls `.tap_borrow_mut()` only in debug builds, and is erased in release
- `tap_ref_dbg`: Calls `.tap_ref()` only in debug builds, and is erased in release
- `tap_ref_mut_dbg`: Calls `.tap_ref_mut()` only in debug builds, and is erased in release
- `tap_deref_dbg`: Calls `.tap_deref()` only in debug builds, and is erased in release
- `tap_deref_mut_dbg`: Calls `.tap_deref_mut()` only in debug builds, and is erased in release



## tap::tap::TapFallible

*Trait*

 Fallible tapping, conditional on the optional success of an expression.

This trait is intended for use on types that express the concept of “fallible
presence”, primarily the [`Result`] monad. It provides taps that inspect the
container to determine if the effect function should execute or not.

> Note: This trait would ideally be implemented as a blanket over all
> [`std::ops::Try`] implementors. When `Try` stabilizes, this crate can be
> updated to do so.

[`Result`]: https://doc.rust-lang.org/std/result/enum.Result.html
[`std::ops::Try`]: https://doc.rust-lang.org/std/ops/trait.Try.html

**Methods:**

- `Ok`: The interior type used to indicate a successful construction.
- `Err`: The interior type used to indicate a failed construction.
- `tap_ok`: Immutably accesses an interior success value.
- `tap_ok_mut`: Mutably accesses an interior success value.
- `tap_err`: Immutably accesses an interior failure value.
- `tap_err_mut`: Mutably accesses an interior failure value.
- `tap_ok_dbg`: Calls `.tap_ok()` only in debug builds, and is erased in release builds.
- `tap_ok_mut_dbg`: Calls `.tap_ok_mut()` only in debug builds, and is erased in release
- `tap_err_dbg`: Calls `.tap_err()` only in debug builds, and is erased in release
- `tap_err_mut_dbg`: Calls `.tap_err_mut()` only in debug builds, and is erased in release



## tap::tap::TapOptional

*Trait*

 Optional tapping, conditional on the optional presence of a value.

This trait is intended for use on types that express the concept of “optional
presence”, primarily the [`Option`] monad. It provides taps that inspect the
container to determine if the effect function should execute or not.

> Note: This trait is a specialization of [`TapFallible`], and exists because
> the [`std::ops::Try`] trait is still unstable. When `Try` stabilizes, this
> trait can be removed, and `TapFallible` blanket-applied to all `Try`
> implementors.

[`Option`]: https://doc.rust-lang.org/std/option/enum.Option.html
[`TapFallible`]: trait.TapFallible.html
[`std::ops::Try`]: https://doc.rust-lang.org/std/ops/trait.Try.html

**Methods:**

- `Val`: The interior type that the container may or may not carry.
- `tap_some`: Immutabily accesses an interior value only when it is present.
- `tap_some_mut`: Mutably accesses an interor value only when it is present.
- `tap_none`: Runs an effect function when the container is empty.
- `tap_some_dbg`: Calls `.tap_some()` only in debug builds, and is erased in release
- `tap_some_mut_dbg`: Calls `.tap_some_mut()` only in debug builds, and is erased in release
- `tap_none_dbg`: Calls `.tap_none()` only in debug builds, and is erased in release



