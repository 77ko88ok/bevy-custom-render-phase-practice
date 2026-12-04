**bevy_math > affine3**

# Module: affine3

## Contents

**Traits**

- [`Affine3Ext`](#affine3ext) - Extension trait for [`Affine3`]

---

## bevy_math::affine3::Affine3Ext

*Trait*

Extension trait for [`Affine3`]

**Methods:**

- `from_transpose`: Generates an [`Affine3`] from a transposed 3x4 matrix.
- `to_transpose`: Calculates the transpose of the affine 4x3 matrix to a 3x4 and formats it for packing into GPU buffers
- `inverse_transpose_3x3`: Calculates the inverse transpose of the 3x3 matrix and formats it for packing into GPU buffers



