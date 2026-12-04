**bevy_shape > sampling**

# Module: sampling

## Contents

**Modules**

- [`mesh_sampling`](#mesh_sampling) - Functionality related to random sampling from triangle meshes.
- [`shape_sampling`](#shape_sampling) - The [`ShapeSample`] trait, allowing random sampling from geometric shapes.

---

## Module: mesh_sampling

Functionality related to random sampling from triangle meshes.



## Module: shape_sampling

The [`ShapeSample`] trait, allowing random sampling from geometric shapes.

At the most basic level, this allows sampling random points from the interior and boundary of
geometric primitives. For example:
```
# use bevy_shape::*;
# use rand::SeedableRng;
# use rand::rngs::StdRng;
// Get some `RngExt`:
let mut rng: StdRng = rand::make_rng();
// Make a circle of radius 2:
let circle = Circle::new(2.0);
// Get a point inside this circle uniformly at random:
let interior_pt = circle.sample_interior(&mut rng);
// Get a point on the circle's boundary uniformly at random:
let boundary_pt = circle.sample_boundary(&mut rng);
```

For repeated sampling, `ShapeSample` also includes methods for accessing a [`Distribution`]:
```
# use bevy_shape::*;
# use bevy_math::Vec2;
# use rand::SeedableRng;
# use rand::rngs::StdRng;
# use rand::distr::Distribution;
# let mut rng1: StdRng = rand::make_rng();
# let mut rng2: StdRng = rand::make_rng();
// Use a rectangle this time:
let rectangle = Rectangle::new(1.0, 2.0);
// Get an iterator that spits out random interior points:
let interior_iter = rectangle.interior_dist().sample_iter(&mut rng1);
// Collect random interior points from the iterator:
let interior_pts: Vec<Vec2> = interior_iter.take(1000).collect();
// Similarly, get an iterator over many random boundary points and collect them:
let boundary_pts: Vec<Vec2> = rectangle.boundary_dist().sample_iter(&mut rng2).take(1000).collect();
```

In any case, the [`RngExt`] used as the source of randomness must be provided explicitly.



