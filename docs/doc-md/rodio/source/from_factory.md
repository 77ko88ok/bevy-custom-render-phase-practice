**rodio > source > from_factory**

# Module: source::from_factory

## Contents

**Structs**

- [`FromFactoryIter`](#fromfactoryiter) - Internal type used by `from_factory`.

**Functions**

- [`from_factory`](#from_factory) - Builds a source that chains sources built from a factory.

---

## rodio::source::from_factory::FromFactoryIter

*Struct*

Internal type used by `from_factory`.

**Generic Parameters:**
- F

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<S>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## rodio::source::from_factory::from_factory

*Function*

Builds a source that chains sources built from a factory.

The `factory` parameter is a function that produces a source. The source is then played.
Whenever the source ends, `factory` is called again in order to produce the source that is
played next.

If the `factory` closure returns `None`, then the sound ends.

```rust
fn from_factory<F, S>(factory: F) -> crate::source::FromIter<FromFactoryIter<F>>
```



