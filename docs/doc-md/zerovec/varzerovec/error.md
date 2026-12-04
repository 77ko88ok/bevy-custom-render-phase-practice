**zerovec > varzerovec > error**

# Module: varzerovec::error

## Contents

**Enums**

- [`VarZeroVecFormatError`](#varzerovecformaterror)

---

## zerovec::varzerovec::error::VarZeroVecFormatError

*Enum*

**Variants:**
- `Metadata` - The byte buffer was not in the appropriate format for [`VarZeroVec`](crate::VarZeroVec).
- `Values(crate::ule::UleError)` - One of the values could not be decoded.



