**moxcms > chad**

# Module: chad

## Contents

**Functions**

- [`adapt_to_d50`](#adapt_to_d50)
- [`adapt_to_d50_d`](#adapt_to_d50_d)
- [`adapt_to_illuminant`](#adapt_to_illuminant)
- [`adapt_to_illuminant_d`](#adapt_to_illuminant_d)
- [`adapt_to_illuminant_xyz`](#adapt_to_illuminant_xyz)
- [`adapt_to_illuminant_xyz_d`](#adapt_to_illuminant_xyz_d)
- [`adaption_matrix`](#adaption_matrix)
- [`adaption_matrix_d`](#adaption_matrix_d)

---

## moxcms::chad::adapt_to_d50

*Function*

```rust
fn adapt_to_d50(r: crate::matrix::Matrix3f, source_white_pt: crate::XyY) -> crate::matrix::Matrix3f
```



## moxcms::chad::adapt_to_d50_d

*Function*

```rust
fn adapt_to_d50_d(r: crate::Matrix3d, source_white_pt: crate::XyY) -> crate::Matrix3d
```



## moxcms::chad::adapt_to_illuminant

*Function*

```rust
fn adapt_to_illuminant(r: crate::matrix::Matrix3f, source_white_pt: crate::XyY, illuminant_xyz: crate::matrix::Xyz) -> crate::matrix::Matrix3f
```



## moxcms::chad::adapt_to_illuminant_d

*Function*

```rust
fn adapt_to_illuminant_d(r: crate::Matrix3d, source_white_pt: crate::XyY, illuminant_xyz: crate::matrix::Xyz) -> crate::Matrix3d
```



## moxcms::chad::adapt_to_illuminant_xyz

*Function*

```rust
fn adapt_to_illuminant_xyz(r: crate::matrix::Matrix3f, source_white_pt: crate::matrix::Xyz, illuminant_xyz: crate::matrix::Xyz) -> crate::matrix::Matrix3f
```



## moxcms::chad::adapt_to_illuminant_xyz_d

*Function*

```rust
fn adapt_to_illuminant_xyz_d(r: crate::Matrix3d, source_white_pt: crate::matrix::Xyz, illuminant_xyz: crate::matrix::Xyz) -> crate::Matrix3d
```



## moxcms::chad::adaption_matrix

*Function*

```rust
fn adaption_matrix(source_illumination: crate::matrix::Xyz, target_illumination: crate::matrix::Xyz) -> crate::matrix::Matrix3f
```



## moxcms::chad::adaption_matrix_d

*Function*

```rust
fn adaption_matrix_d(source_illumination: crate::matrix::Xyz, target_illumination: crate::matrix::Xyz) -> crate::Matrix3d
```



