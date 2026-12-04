# rand

Random-number generators and samplers

# Quick Start

```
// rand::random() supports many common types:
println!("Uniform i8 sample: {}", match rand::random() {
    0i8 => "zero",
    i if i > 0 => "positive",
    _ => "negative",
});

// Ranged sampling:
use std::f32::consts::PI;
println!("Angle: {} radians", rand::random_range(-PI..PI));
```

See also [The Book: Quick Start](https://rust-random.github.io/book/quick-start.html).

## Modules

### [`rand`](rand.md)

*1 struct, 4 modules*

### [`distr`](distr.md)

*1 struct, 3 modules*

### [`distr::bernoulli`](distr/bernoulli.md)

*1 enum, 1 struct*

### [`distr::bernoulli::Bernoulli`](distr/bernoulli/Bernoulli.md)

*1 function*

### [`distr::distribution`](distr/distribution.md)

*2 structs, 2 traits*

### [`distr::float`](distr/float.md)

*2 structs*

### [`distr::other`](distr/other.md)

*2 structs*

### [`distr::slice`](distr/slice.md)

*2 structs*

### [`distr::slice::Choose`](distr/slice/Choose.md)

*1 function*

### [`distr::uniform`](distr/uniform.md)

*1 enum, 1 struct, 4 traits*

### [`distr::uniform::Uniform`](distr/uniform/Uniform.md)

*2 functions*

### [`distr::uniform::float`](distr/uniform/float.md)

*1 struct*

### [`distr::uniform::int`](distr/uniform/int.md)

*2 structs*

### [`distr::uniform::other`](distr/uniform/other.md)

*2 structs*

### [`distr::weighted`](distr/weighted.md)

*1 enum, 1 trait*

### [`distr::weighted::weighted_index`](distr/weighted/weighted_index.md)

*2 structs*

### [`distr::weighted::weighted_index::WeightedIndex`](distr/weighted/weighted_index/WeightedIndex.md)

*2 functions*

### [`rng`](rng.md)

*2 traits*

### [`rngs::small`](rngs/small.md)

*1 struct*

### [`rngs::xoshiro128plusplus`](rngs/xoshiro128plusplus.md)

*1 struct*

### [`rngs::xoshiro256plusplus`](rngs/xoshiro256plusplus.md)

*1 struct*

### [`seq`](seq.md)

*1 module*

### [`seq::index`](seq/index.md)

*1 function*

### [`seq::index_`](seq/index_.md)

*2 functions, 3 enums*

### [`seq::iterator`](seq/iterator.md)

*1 trait*

### [`seq::slice`](seq/slice.md)

*1 struct, 1 type alias, 3 traits*

