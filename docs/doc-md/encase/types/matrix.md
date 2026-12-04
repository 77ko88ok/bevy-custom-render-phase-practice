**encase > types > matrix**

# Module: types::matrix

## Contents

**Structs**

- [`MatrixMetadata`](#matrixmetadata)

**Traits**

- [`AsMutMatrixParts`](#asmutmatrixparts) - Enables writing to the matrix (via `&mut [[T; R]; C]`)
- [`AsRefMatrixParts`](#asrefmatrixparts) - Enables reading from the matrix (via `&[[T; R]; C]`)
- [`FromMatrixParts`](#frommatrixparts) - Enables the creation of a matrix (via `[[T; R]; C]`)
- [`MatrixScalar`](#matrixscalar)

---

## encase::types::matrix::AsMutMatrixParts

*Trait*

Enables writing to the matrix (via `&mut [[T; R]; C]`)

**Methods:**

- `as_mut_parts`



## encase::types::matrix::AsRefMatrixParts

*Trait*

Enables reading from the matrix (via `&[[T; R]; C]`)

**Methods:**

- `as_ref_parts`



## encase::types::matrix::FromMatrixParts

*Trait*

Enables the creation of a matrix (via `[[T; R]; C]`)

**Methods:**

- `from_parts`



## encase::types::matrix::MatrixMetadata

*Struct*

**Fields:**
- `col_padding: u64`



## encase::types::matrix::MatrixScalar

*Trait*



