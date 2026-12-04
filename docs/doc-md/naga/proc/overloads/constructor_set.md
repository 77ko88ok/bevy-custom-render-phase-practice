**naga > proc > overloads > constructor_set**

# Module: proc::overloads::constructor_set

## Contents

**Enums**

- [`ConstructorSize`](#constructorsize) - The sizes a member of [`ConstructorSet`] might have.

---

## naga::proc::overloads::constructor_set::ConstructorSize

*Enum*

The sizes a member of [`ConstructorSet`] might have.

**Variants:**
- `Scalar` - The constructor is [`SCALAR`].
- `Vector(ir::VectorSize)` - The constructor is `VECN` for some `N`.
- `Matrix{ columns: ir::VectorSize, rows: ir::VectorSize }` - The constructor is `MATCXR` for some `C` and `R`.



