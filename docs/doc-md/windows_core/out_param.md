**windows_core > out_param**

# Module: out_param

## Contents

**Traits**

- [`OutParam`](#outparam) - Provides automatic parameter conversion in cases where the Windows API expects implicit conversion support.

---

## windows_core::out_param::OutParam

*Trait*

Provides automatic parameter conversion in cases where the Windows API expects implicit conversion support.

This is a mutable version of [Param] meant to support out parameters.
There is no need to implement this trait. Blanket implementations are provided for all applicable Windows types.



