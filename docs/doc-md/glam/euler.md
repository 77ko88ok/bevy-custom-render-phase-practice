**glam > euler**

# Module: euler

## Contents

**Enums**

- [`EulerRot`](#eulerrot) - Euler rotation sequences.

---

## glam::euler::EulerRot

*Enum*

Euler rotation sequences.

The three elemental rotations may be extrinsic (rotations about the axes xyz of the original
coordinate system, which is assumed to remain motionless), or intrinsic (rotations about the
axes of the rotating coordinate system XYZ, solidary with the moving body, which changes its
orientation after each elemental rotation).

```
# use glam::{EulerRot, Mat3};
# let i = core::f32::consts::FRAC_PI_2;
# let j = core::f32::consts::FRAC_PI_4;
# let k = core::f32::consts::FRAC_PI_8;
let m_intrinsic = Mat3::from_rotation_x(i) * Mat3::from_rotation_y(j) * Mat3::from_rotation_z(k);
let n_intrinsic = Mat3::from_euler(EulerRot::XYZ, i, j, k);
assert!(m_intrinsic.abs_diff_eq(n_intrinsic, 2e-6));

let m_extrinsic = Mat3::from_rotation_z(k) * Mat3::from_rotation_y(j) * Mat3::from_rotation_x(i);
let n_extrinsic = Mat3::from_euler(EulerRot::XYZEx, i, j, k);
assert!(m_extrinsic.abs_diff_eq(n_extrinsic, 2e-6));
```


**Variants:**
- `ZYX` - Intrinsic three-axis rotation ZYX
- `ZXY` - Intrinsic three-axis rotation ZXY
- `YXZ` - Intrinsic three-axis rotation YXZ
- `YZX` - Intrinsic three-axis rotation YZX
- `XYZ` - Intrinsic three-axis rotation XYZ
- `XZY` - Intrinsic three-axis rotation XZY
- `ZYZ` - Intrinsic two-axis rotation ZYZ
- `ZXZ` - Intrinsic two-axis rotation ZXZ
- `YXY` - Intrinsic two-axis rotation YXY
- `YZY` - Intrinsic two-axis rotation YZY
- `XYX` - Intrinsic two-axis rotation XYX
- `XZX` - Intrinsic two-axis rotation XZX
- `ZYXEx` - Extrinsic three-axis rotation ZYX
- `ZXYEx` - Extrinsic three-axis rotation ZXY
- `YXZEx` - Extrinsic three-axis rotation YXZ
- `YZXEx` - Extrinsic three-axis rotation YZX
- `XYZEx` - Extrinsic three-axis rotation XYZ
- `XZYEx` - Extrinsic three-axis rotation XZY
- `ZYZEx` - Extrinsic two-axis rotation ZYZ
- `ZXZEx` - Extrinsic two-axis rotation ZXZ
- `YXYEx` - Extrinsic two-axis rotation YXY
- `YZYEx` - Extrinsic two-axis rotation YZY
- `XYXEx` - Extrinsic two-axis rotation XYX
- `XZXEx` - Extrinsic two-axis rotation XZX

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self` - Default `YXZ` as yaw (y-axis), pitch (x-axis), roll (z-axis).
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`



