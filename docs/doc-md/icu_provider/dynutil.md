**icu_provider > dynutil**

# Module: dynutil

## Contents

**Traits**

- [`UpcastDataPayload`](#upcastdatapayload) - Trait to allow conversion from `DataPayload<T>` to `DataPayload<S>`.

---

## icu_provider::dynutil::UpcastDataPayload

*Trait*

Trait to allow conversion from `DataPayload<T>` to `DataPayload<S>`.

This trait can be manually implemented in order to enable [`impl_dynamic_data_provider`].

**Methods:**

- `upcast`: Upcast a `DataPayload<T>` to a `DataPayload<S>` where `T` implements trait `S`.



