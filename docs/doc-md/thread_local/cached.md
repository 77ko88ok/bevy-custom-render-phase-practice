**thread_local > cached**

# Module: cached

## Contents

**Structs**

- [`CachedIntoIter`](#cachedintoiter) - An iterator that moves out of a `CachedThreadLocal`.
- [`CachedIterMut`](#cacheditermut) - Mutable iterator over the contents of a `CachedThreadLocal`.
- [`CachedThreadLocal`](#cachedthreadlocal) - Wrapper around [`ThreadLocal`].

---

## thread_local::cached::CachedIntoIter

*Struct*

An iterator that moves out of a `CachedThreadLocal`.

**Generic Parameters:**
- T

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## thread_local::cached::CachedIterMut

*Struct*

Mutable iterator over the contents of a `CachedThreadLocal`.

**Generic Parameters:**
- 'a
- T

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut T>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## thread_local::cached::CachedThreadLocal

*Struct*

Wrapper around [`ThreadLocal`].

This used to add a fast path for a single thread, however that has been
obsoleted by performance improvements to [`ThreadLocal`] itself.

**Generic Parameters:**
- T

**Methods:**

- `fn get_or_default(self: &Self) -> &T` - Returns the element for the current thread, or creates a default one if
- `fn new() -> CachedThreadLocal<T>` - Creates a new empty `CachedThreadLocal`.
- `fn get(self: &Self) -> Option<&T>` - Returns the element for the current thread, if it exists.
- `fn get_or<F>(self: &Self, create: F) -> &T` - Returns the element for the current thread, or creates it if it doesn't
- `fn get_or_try<F, E>(self: &Self, create: F) -> Result<&T, E>` - Returns the element for the current thread, or creates it if it doesn't
- `fn iter_mut(self: & mut Self) -> CachedIterMut<T>` - Returns a mutable iterator over the local values of all threads.
- `fn clear(self: & mut Self)` - Removes all thread-specific values from the `ThreadLocal`, effectively

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> CachedThreadLocal<T>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> CachedIntoIter<T>`



