**tap > conv**

# Module: conv

## Contents

**Traits**

- [`Conv`](#conv) - Wraps `Into::<T>::into` as a method that can be placed in pipelines.
- [`TryConv`](#tryconv) - Wraps `TryInto::<T>::try_into` as a method that can be placed in pipelines.

---

## tap::conv::Conv

*Trait*

Wraps `Into::<T>::into` as a method that can be placed in pipelines.

**Methods:**

- `conv`: Converts `self` into `T` using `Into<T>`.



## tap::conv::TryConv

*Trait*

Wraps `TryInto::<T>::try_into` as a method that can be placed in pipelines.

**Methods:**

- `try_conv`: Attempts to convert `self` into `T` using `TryInto<T>`.



