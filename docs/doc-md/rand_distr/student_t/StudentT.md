**rand_distr > student_t > StudentT**

# Module: student_t::StudentT

## Contents

**Functions**

- [`new`](#new) - Create a new Student t-distribution with `ν` (nu)

---

## rand_distr::student_t::StudentT::new

*Function*

Create a new Student t-distribution with `ν` (nu)
degrees of freedom.

```rust
fn new(nu: F) -> Result<StudentT<F>, ChiSquaredError>
```



