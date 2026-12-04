**rand**

# Module: rand

## Contents

**Modules**

- [`distr`](#distr) - Generating random samples from probability distributions
- [`prelude`](#prelude) - Convenience re-export of common members
- [`rngs`](#rngs) - Random number generators and adapters
- [`seq`](#seq) - Sequence-related functionality

**Structs**

- [`RngReader`](#rngreader) - Adapter to support [`std::io::Read`] over a [`TryRng`]

---

## rand::RngReader

*Struct*

Adapter to support [`std::io::Read`] over a [`TryRng`]

# Examples

```no_run
use std::{io, io::Read};
use std::fs::File;
use rand::{rngs::SysRng, RngReader};

io::copy(
    &mut RngReader(SysRng).take(100),
    &mut File::create("/tmp/random.bytes").unwrap()
).unwrap();
```

**Generic Parameters:**
- R

**Tuple Struct**: `(R)`

**Trait Implementations:**

- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> Result<usize, std::io::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## Module: distr

Generating random samples from probability distributions

# Quick start

```
use rand::RngExt;
let mut rng = rand::rng();

eprintln!("A letter: {}", rng.sample(rand::distr::Alphabetic) as char);

let percent_range = rand::distr::Uniform::try_from(0..=100).unwrap();
eprintln!("Percentage: {}%", rng.sample(&percent_range));
```

# `Distribution` trait

Abstractly, a [probability distribution] describes the probability of
occurrence of each value in its sample space.

More concretely, a sampler `X` implementing
<code>[Distribution][]&lt;T&gt;</code> is an algorithm for choosing values
from the sample space `T` (or a subset of `T`) using randomness from an
[`Rng`].
Typically the sampler `X` emulates some like-named probability distribution
(for example, [`Bernoulli`] emulates the
[Bernoulli distribution](https://en.wikipedia.org/wiki/Bernoulli_distribution)).

## The Standard Uniform distribution

The [`StandardUniform`] distribution is perhaps the most important sampler,
representing the "default" probability distribution for a type.
Its distribution is expected to be uniform. For `bool`, `char` and integer
types the sample space equals that of the type (i.e. any valid value of that
type may be yielded), but for floating-point types the sample range is
arbitrarily set to `0.0..1.0`.

Implementing [`Distribution<T>`] for [`StandardUniform`] for type `T`
enables sampling type `T` using [`RngExt::random`] and (by extension)
[`rand::random`].

### Other standard uniform distributions

[`Alphanumeric`] is a simple distribution to sample random letters and
numbers of the `char` type; in contrast [`StandardUniform`] may sample any valid
`char`.

There's also an [`Alphabetic`] distribution which acts similarly to [`Alphanumeric`] but
doesn't include digits.

For floats (`f32`, `f64`), [`StandardUniform`] samples from `[0, 1)`. Also
provided are [`Open01`] (samples from `(0, 1)`) and [`OpenClosed01`]
(samples from `(0, 1]`). No option is provided to sample from `[0, 1]`; it
is suggested to use one of the above half-open ranges since the failure to
sample a value which would have a low chance of being sampled anyway is
rarely an issue in practice.

## Parameterized Uniform distributions

The [`Uniform`] distribution provides uniform sampling over a specified
range on a subset of the types supported by the above distributions.

Implementations support single-value-sampling via
[`Rng::random_range(Range)`](RngExt::random_range).
Where a fixed (non-`const`) range will be sampled many times, it is likely
faster to pre-construct a [`Distribution`] object using
[`Uniform::new`], [`Uniform::new_inclusive`] or `From<Range>`.

## Non-uniform sampling

Sampling a simple true/false outcome with a given probability has a name:
the [`Bernoulli`] distribution (this is used by [`RngExt::random_bool`]).

For weighted sampling of discrete values see the [`weighted`] module.

This crate no longer includes other non-uniform distributions; instead
it is recommended that you use either [`rand_distr`] or [`statrs`].


[probability distribution]: https://en.wikipedia.org/wiki/Probability_distribution
[`rand_distr`]: https://crates.io/crates/rand_distr
[`statrs`]: https://crates.io/crates/statrs
[`rand::random`]: crate::random
[`rand_distr`]: https://crates.io/crates/rand_distr
[`statrs`]: https://crates.io/crates/statrs
[`Rng`]: crate::Rng



## Module: prelude

Convenience re-export of common members

Like the standard library's prelude, this module simplifies importing of
common items. Unlike the standard prelude, the contents of this module must
be imported manually:

```
use rand::prelude::*;
# let mut r: StdRng = rand::make_rng();
# let _: f32 = r.random();
```



## Module: rngs

Random number generators and adapters

## Generators

This crate provides a small selection of generators.
See also [Types of generators] and [Our RNGs] in the book.

##### Non-deterministic generators

-   [`SysRng`] is a stateless interface over the operating system's random number
    source. This is typically secure with some form of periodic re-seeding.
-   [`ThreadRng`], provided by [`crate::rng()`], is a handle to a
    thread-local generator with periodic seeding from [`SysRng`]. Because this
    is local, it is typically much faster than [`SysRng`]. It should be
    secure, but see documentation on [`ThreadRng`].

##### Standard generators

These use selected best-in-class algorithms. They are deterministic but not
portable: the algorithms may be changed in any release and may be
platform-dependent.

-   [`StdRng`] is a CSPRNG chosen for good performance and trust of security
    (based on reviews, maturity and usage). The current algorithm is
    [`ChaCha12Rng`], which is well established and rigorously analysed.
    [`StdRng`] is the deterministic generator used by [`ThreadRng`] but
    without the periodic reseeding or thread-local management.
-   [`SmallRng`] is a relatively simple, insecure generator designed to be
    fast, use little memory, and pass various statistical tests of
    randomness quality. The current algorithm is one of the Xoshiro
    generators below, depending on the target's pointer size.

##### Named portable generators

These are similar to the [standard generators](#standard-generators), but
with the additional [guarantees of reproducibility]:

-   [`Xoshiro256PlusPlus`] is a very fast 64-bit insecure generator using
    256 bits of state with good performance in statistical tests of quality
-   [`Xoshiro128PlusPlus`] is a very fast 32-bit insecure generator using
    128 bits of state with good performance in statistical tests of quality
-   [`ChaCha8Rng`], [`ChaCha12Rng`] and [`ChaCha20Rng`] are generators over
    the ChaCha stream cipher designed by Daniel J. Bernstein[^1].

### Additional generators

-   The [`rdrand`] crate provides an interface to the RDRAND and RDSEED
    instructions available in modern Intel and AMD CPUs.
-   The [`rand_jitter`] crate provides a user-space implementation of
    entropy harvesting from CPU timer jitter, but is very slow and has
    [security issues](https://github.com/rust-random/rand/issues/699).
-   The [`rand_pcg`] crate provides portable implementations of a subset
    of the [PCG] family of small, insecure generators
-   The [`rand_xoshiro`] crate provides portable implementations of the
    [xoshiro] family of small, insecure generators

For more, search [crates with the `rng` tag].

## Traits and functionality

All generators implement [`TryRng`]. Most implement [`Rng`] (i.e.
`TryRng<Error = Infallible>`) and thus also implement [`RngExt`].
See also the [Random Values] chapter in the book.

Secure RNGs may additionally implement the [`CryptoRng`] trait.

Use the [`rand_core`] crate when implementing your own RNGs.

[^1]: D. J. Bernstein, [*ChaCha, a variant of Salsa20*](https://cr.yp.to/chacha.html)

[guarantees of reproducibility]: https://rust-random.github.io/book/crate-reprod.html
[Types of generators]: https://rust-random.github.io/book/guide-gen.html
[Our RNGs]: https://rust-random.github.io/book/guide-rngs.html
[Random Values]: https://rust-random.github.io/book/guide-values.html
[`RngExt`]: crate::RngExt
[`TryRng`]: crate::TryRng
[`Rng`]: crate::Rng
[`CryptoRng`]: crate::CryptoRng
[`SeedableRng`]: crate::SeedableRng
[`rdrand`]: https://crates.io/crates/rdrand
[`rand_jitter`]: https://crates.io/crates/rand_jitter
[`rand_pcg`]: https://crates.io/crates/rand_pcg
[`rand_xoshiro`]: https://crates.io/crates/rand_xoshiro
[crates with the `rng` tag]: https://crates.io/keywords/rng
[chacha]: https://cr.yp.to/chacha.html
[PCG]: https://www.pcg-random.org/
[xoshiro]: https://prng.di.unimi.it/



## Module: seq

Sequence-related functionality

This module provides:

*   [`IndexedRandom`] for sampling slices and other indexable lists
*   [`IndexedMutRandom`] for sampling slices and other mutably indexable lists
*   [`SliceRandom`] for mutating slices
*   [`IteratorRandom`] for sampling iterators
*   [`index::sample`] low-level API to choose multiple indices from
    `0..length`

Also see:

*   [`crate::distr::weighted::WeightedIndex`] distribution which provides
    weighted index sampling.

In order to make results reproducible across 32-64 bit architectures, all
`usize` indices are sampled as a `u32` where possible (also providing a
small performance boost in some cases).



