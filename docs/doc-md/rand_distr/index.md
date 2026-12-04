# rand_distr

Generating random samples from probability distributions.

## Re-exports

This crate is a super-set of the [`rand::distr`] module. See the
[`rand::distr`] module documentation for an overview of the core
[`Distribution`] trait and implementations.

The following are re-exported:

- The [`Distribution`] trait and [`Iter`] helper type
- The [`StandardUniform`], [`Alphanumeric`], [`Uniform`], [`OpenClosed01`],
  [`Open01`], [`Bernoulli`] distributions
- The [`weighted`] module

## Distributions

This crate provides the following probability distributions:

- Related to real-valued quantities that grow linearly
  (e.g. errors, offsets):
  - [`Normal`] distribution, and [`StandardNormal`] as a primitive
  - [`SkewNormal`] distribution
  - [`Cauchy`] distribution
- Related to Bernoulli trials (yes/no events, with a given probability):
  - [`Binomial`] distribution
  - [`Geometric`] distribution
  - [`Hypergeometric`] distribution
- Related to positive real-valued quantities that grow exponentially
  (e.g. prices, incomes, populations):
  - [`LogNormal`] distribution
- Related to the occurrence of independent events at a given rate:
  - [`Pareto`] distribution
  - [`Poisson`] distribution
  - [`Exp`]onential distribution, and [`Exp1`] as a primitive
  - [`Weibull`] distribution
  - [`Gumbel`] distribution
  - [`Frechet`] distribution
  - [`Zeta`] distribution
  - [`Zipf`] distribution
- Gamma and derived distributions:
  - [`Gamma`] distribution
  - [`ChiSquared`] distribution
  - [`StudentT`] distribution
  - [`FisherF`] distribution
- Triangular distribution:
  - [`Beta`] distribution
  - [`Triangular`] distribution
- Multivariate probability distributions
  - [`multi::Dirichlet`] distribution
  - [`UnitSphere`] distribution
  - [`UnitBall`] distribution
  - [`UnitCircle`] distribution
  - [`UnitDisc`] distribution
- Misc. distributions
  - [`InverseGaussian`] distribution
  - [`NormalInverseGaussian`] distribution

## Modules

### [`rand_distr`](rand_distr.md)

*2 modules*

### [`beta`](beta.md)

*1 enum, 1 struct*

### [`beta::Beta`](beta/Beta.md)

*1 function*

### [`binomial`](binomial.md)

*1 enum, 1 struct*

### [`binomial::Binomial`](binomial/Binomial.md)

*1 function*

### [`cauchy`](cauchy.md)

*1 enum, 1 struct*

### [`cauchy::Cauchy`](cauchy/Cauchy.md)

*1 function*

### [`chi_squared`](chi_squared.md)

*1 enum, 1 struct*

### [`chi_squared::ChiSquared`](chi_squared/ChiSquared.md)

*1 function*

### [`exponential`](exponential.md)

*1 enum, 2 structs*

### [`exponential::Exp`](exponential/Exp.md)

*1 function*

### [`fisher_f`](fisher_f.md)

*1 enum, 1 struct*

### [`fisher_f::FisherF`](fisher_f/FisherF.md)

*1 function*

### [`frechet`](frechet.md)

*1 enum, 1 struct*

### [`frechet::Frechet`](frechet/Frechet.md)

*1 function*

### [`gamma`](gamma.md)

*1 enum, 1 struct*

### [`gamma::Gamma`](gamma/Gamma.md)

*1 function*

### [`geometric`](geometric.md)

*1 enum, 2 structs*

### [`geometric::Geometric`](geometric/Geometric.md)

*1 function*

### [`gumbel`](gumbel.md)

*1 enum, 1 struct*

### [`gumbel::Gumbel`](gumbel/Gumbel.md)

*1 function*

### [`hypergeometric`](hypergeometric.md)

*1 enum, 1 struct*

### [`hypergeometric::Hypergeometric`](hypergeometric/Hypergeometric.md)

*1 function*

### [`inverse_gaussian`](inverse_gaussian.md)

*1 enum, 1 struct*

### [`inverse_gaussian::InverseGaussian`](inverse_gaussian/InverseGaussian.md)

*1 function*

### [`multi`](multi.md)

*2 traits*

### [`multi::dirichlet`](multi/dirichlet.md)

*1 enum, 1 struct*

### [`normal`](normal.md)

*1 enum, 3 structs*

### [`normal::LogNormal`](normal/LogNormal.md)

*1 function*

### [`normal::Normal`](normal/Normal.md)

*1 function*

### [`normal_inverse_gaussian`](normal_inverse_gaussian.md)

*1 enum, 1 struct*

### [`normal_inverse_gaussian::NormalInverseGaussian`](normal_inverse_gaussian/NormalInverseGaussian.md)

*1 function*

### [`pareto`](pareto.md)

*1 enum, 1 struct*

### [`pareto::Pareto`](pareto/Pareto.md)

*1 function*

### [`pert`](pert.md)

*1 enum, 2 structs*

### [`poisson`](poisson.md)

*1 enum, 1 struct*

### [`poisson::Poisson`](poisson/Poisson.md)

*1 function*

### [`skew_normal`](skew_normal.md)

*1 enum, 1 struct*

### [`skew_normal::SkewNormal`](skew_normal/SkewNormal.md)

*1 function*

### [`student_t`](student_t.md)

*1 struct*

### [`student_t::StudentT`](student_t/StudentT.md)

*1 function*

### [`triangular`](triangular.md)

*1 enum, 1 struct*

### [`triangular::Triangular`](triangular/Triangular.md)

*1 function*

### [`unit_ball`](unit_ball.md)

*1 struct*

### [`unit_circle`](unit_circle.md)

*1 struct*

### [`unit_disc`](unit_disc.md)

*1 struct*

### [`unit_sphere`](unit_sphere.md)

*1 struct*

### [`weibull`](weibull.md)

*1 enum, 1 struct*

### [`weibull::Weibull`](weibull/Weibull.md)

*1 function*

### [`weighted::weighted_alias`](weighted/weighted_alias.md)

*1 struct, 1 trait*

### [`weighted::weighted_tree`](weighted/weighted_tree.md)

*1 struct*

### [`weighted::weighted_tree::WeightedTreeIndex`](weighted/weighted_tree/WeightedTreeIndex.md)

*1 function*

### [`zeta`](zeta.md)

*1 enum, 1 struct*

### [`zeta::Zeta`](zeta/Zeta.md)

*1 function*

### [`zipf`](zipf.md)

*1 enum, 1 struct*

### [`zipf::Zipf`](zipf/Zipf.md)

*1 function*

