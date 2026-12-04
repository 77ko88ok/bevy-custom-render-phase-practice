**rand_distr > multi**

# Module: multi

## Contents

**Traits**

- [`ConstMultiDistribution`](#constmultidistribution) - An extension of [`MultiDistribution`] for multi-dimensional distributions of fixed dimension
- [`MultiDistribution`](#multidistribution) - A standard abstraction for distributions with multi-dimensional results

---

## rand_distr::multi::ConstMultiDistribution

*Trait*

An extension of [`MultiDistribution`] for multi-dimensional distributions of fixed dimension

Implementations may also implement `Distribution<[T; SAMPLE_LEN]>`.

**Methods:**

- `SAMPLE_LEN`: Constant sample length (dimension of the distribution)



## rand_distr::multi::MultiDistribution

*Trait*

A standard abstraction for distributions with multi-dimensional results

Implementations may also implement `Distribution<Vec<T>>`.

**Methods:**

- `sample_len`: The length of a sample (dimension of the distribution)
- `sample_to_slice`: Sample a multi-dimensional result from the distribution



