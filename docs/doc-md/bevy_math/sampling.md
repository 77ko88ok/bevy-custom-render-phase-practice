**bevy_math > sampling**

# Module: sampling

## Contents

**Modules**

- [`standard`](#standard) - This module holds local implementations of the [`Distribution`] trait for [`StandardUniform`], which

---

## Module: standard

This module holds local implementations of the [`Distribution`] trait for [`StandardUniform`], which
allow certain Bevy math types (those whose values can be randomly generated without additional
input other than an [`RngExt`]) to be produced using [`rand`]'s APIs. It also holds [`FromRng`],
an ergonomic extension to that functionality which permits the omission of type annotations.

For instance:
```
# use rand::{random,  RngExt, SeedableRng, rngs::StdRng, distr::StandardUniform};
# use bevy_math::{Dir3, sampling::FromRng};
let mut rng = StdRng::seed_from_u64(7313429298);
// Random direction using thread-local rng
let random_direction1: Dir3 = random();

// Random direction using the rng constructed above
let random_direction2: Dir3 = rng.random();

// The same as the previous but with different syntax
let random_direction3 = Dir3::from_rng(&mut rng);

// Five random directions, using StandardUniform explicitly
let many_random_directions: Vec<Dir3> = rng.sample_iter(StandardUniform).take(5).collect();
```



