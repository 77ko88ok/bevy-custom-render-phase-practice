**rand_distr > zipf > Zipf**

# Module: zipf::Zipf

## Contents

**Functions**

- [`new`](#new) - Construct a new `Zipf` distribution for a set with `n` elements and a

---

## rand_distr::zipf::Zipf::new

*Function*

Construct a new `Zipf` distribution for a set with `n` elements and a
frequency rank exponent `s`.

The parameter `n` is typically integral, however we use type
<pre><code>F: [Float]</code></pre> in order to permit very large values
and since our implementation requires a floating-point type.

```rust
fn new(n: F, s: F) -> Result<Zipf<F>, Error>
```



