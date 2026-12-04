**crossbeam_utils > atomic > consume**

# Module: atomic::consume

## Contents

**Traits**

- [`AtomicConsume`](#atomicconsume) - Trait which allows reading from primitive atomic types with "consume" ordering.

---

## crossbeam_utils::atomic::consume::AtomicConsume

*Trait*

Trait which allows reading from primitive atomic types with "consume" ordering.

**Methods:**

- `Val`: Type returned by `load_consume`.
- `load_consume`: Loads a value from the atomic using a "consume" memory ordering.



