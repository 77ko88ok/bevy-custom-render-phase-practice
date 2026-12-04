**bevy_shape > sampling > mesh_sampling**

# Module: sampling::mesh_sampling

## Contents

**Structs**

- [`UniformMeshSampler`](#uniformmeshsampler) - A [distribution] that caches data to allow fast sampling from a collection of triangles.

---

## bevy_shape::sampling::mesh_sampling::UniformMeshSampler

*Struct*

A [distribution] that caches data to allow fast sampling from a collection of triangles.
Generally used through [`sample`] or [`sample_iter`].

[distribution]: Distribution
[`sample`]: Distribution::sample
[`sample_iter`]: Distribution::sample_iter

Example
```
# use bevy_math::Vec3;
# use bevy_shape::{*, sampling::mesh_sampling::UniformMeshSampler};
# use rand::{SeedableRng, rngs::StdRng, distr::Distribution};
let faces = Tetrahedron::default().faces();
let sampler = UniformMeshSampler::try_new(faces).unwrap();
let rng = StdRng::seed_from_u64(8765309);
// 50 random points on the tetrahedron:
let samples: Vec<Vec3> = sampler.sample_iter(rng).take(50).collect();
```

**Methods:**

- `fn try_new<T>(triangles: T) -> Result<Self, WeightedError>` - Construct a new [`UniformMeshSampler`] from a list of [triangles].

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> Vec3`



