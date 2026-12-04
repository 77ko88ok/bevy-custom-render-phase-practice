**either > into_either**

# Module: into_either

## Contents

**Traits**

- [`IntoEither`](#intoeither) - Provides methods for converting a type `Self` into either a [`Left`] or [`Right`]

---

## either::into_either::IntoEither

*Trait*

Provides methods for converting a type `Self` into either a [`Left`] or [`Right`]
variant of [`Either<Self, Self>`](Either).

The [`into_either`](IntoEither::into_either) method takes a [`bool`] to determine
whether to convert to [`Left`] or [`Right`].

The [`into_either_with`](IntoEither::into_either_with) method takes a
[predicate function](FnOnce) to determine whether to convert to [`Left`] or [`Right`].

**Methods:**

- `into_either`: Converts `self` into a [`Left`] variant of [`Either<Self, Self>`](Either)
- `into_either_with`: Converts `self` into a [`Left`] variant of [`Either<Self, Self>`](Either)



