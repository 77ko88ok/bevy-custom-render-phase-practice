**thread_local**

# Module: thread_local

## Contents

**Structs**

- [`IntoIter`](#intoiter) - An iterator that moves out of a `ThreadLocal`.
- [`Iter`](#iter) - Iterator over the contents of a `ThreadLocal`.
- [`IterMut`](#itermut) - Mutable iterator over the contents of a `ThreadLocal`.
- [`ThreadLocal`](#threadlocal) - Thread-local variable wrapper

---

## thread_local::IntoIter

*Struct*

An iterator that moves out of a `ThreadLocal`.

**Generic Parameters:**
- T

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## thread_local::Iter

*Struct*

Iterator over the contents of a `ThreadLocal`.

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## thread_local::IterMut

*Struct*

Mutable iterator over the contents of a `ThreadLocal`.

**Generic Parameters:**
- 'a
- T

**Traits:** FusedIterator, ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## thread_local::ThreadLocal

*Struct*

Thread-local variable wrapper

See the [module-level documentation](index.html) for more.

**Generic Parameters:**
- T

**Methods:**

- `fn get_or_default(self: &Self) -> &T` - Returns the element for the current thread, or creates a default one if
- `fn new() -> ThreadLocal<T>` - Creates a new empty `ThreadLocal`.
- `fn with_capacity(capacity: usize) -> ThreadLocal<T>` - Creates a new `ThreadLocal` with an initial capacity. If less than the capacity threads
- `fn get(self: &Self) -> Option<&T>` - Returns the element for the current thread, if it exists.
- `fn get_or<F>(self: &Self, create: F) -> &T` - Returns the element for the current thread, or creates it if it doesn't
- `fn get_or_try<F, E>(self: &Self, create: F) -> Result<&T, E>` - Returns the element for the current thread, or creates it if it doesn't
- `fn iter(self: &Self) -> Iter<T>` - Returns an iterator over the local values of all threads in unspecified
- `fn iter_mut(self: & mut Self) -> IterMut<T>` - Returns a mutable iterator over the local values of all threads in
- `fn clear(self: & mut Self)` - Removes all thread-specific values from the `ThreadLocal`, effectively

**Traits:** Sync

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> IntoIter<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Default**
  - `fn default() -> ThreadLocal<T>`



