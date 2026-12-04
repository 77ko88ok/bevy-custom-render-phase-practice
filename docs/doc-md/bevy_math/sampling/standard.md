**bevy_math > sampling > standard**

# Module: sampling::standard

## Contents

**Traits**

- [`FromRng`](#fromrng) - Ergonomics trait for a type with a [`StandardUniform`] distribution, allowing values to be generated

---

## bevy_math::sampling::standard::FromRng

*Trait*

Ergonomics trait for a type with a [`StandardUniform`] distribution, allowing values to be generated
uniformly from an [`RngExt`] by a method in its own namespace.

Example
```
# use rand::{RngExt, SeedableRng, rngs::StdRng};
# use bevy_math::{Dir3, sampling::FromRng};
let mut rng = StdRng::seed_from_u64(451);
let random_dir = Dir3::from_rng(&mut rng);
```

**Methods:**

- `from_rng`: Construct a value of this type uniformly at random using `rng` as the source of randomness.



