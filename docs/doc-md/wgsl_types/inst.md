**wgsl_types > inst**

# Module: inst

## Contents

**Structs**

- [`ArrayInstance`](#arrayinstance) - Instance of an `array<T, N>` type.
- [`AtomicInstance`](#atomicinstance) - `atomic<T>` Instance.
- [`MatInstance`](#matinstance) - Instance of a `matCxR<T>` type.
- [`PtrInstance`](#ptrinstance) - Instance of a `ptr<AS,T,AM>` type.
- [`RefInstance`](#refinstance) - Instance of a `ref<AS,T,AM>` type.
- [`StructInstance`](#structinstance) - Instance of a `struct` type.
- [`VecInstance`](#vecinstance) - Instance of a `vecN<T>` type.

**Enums**

- [`Instance`](#instance) - Instance of a plain type.
- [`LiteralInstance`](#literalinstance) - Instance of a numeric literal type.
- [`MemView`](#memview) - Path to a memory view of an instance.

---

## wgsl_types::inst::ArrayInstance

*Struct*

Instance of an `array<T, N>` type.

Reference: <https://www.w3.org/TR/WGSL/#array-types>

**Fields:**
- `runtime_sized: bool`

**Methods:**

- `fn new(components: Vec<Instance>, runtime_sized: bool) -> Self` - Construct an `array`.
- `fn n(self: &Self) -> usize` - The element count.
- `fn get(self: &Self, i: usize) -> Option<&Instance>` - Get an element by index.
- `fn get_mut(self: & mut Self, i: usize) -> Option<& mut Instance>` - Get an element by index.
- `fn iter(self: &Self) -> impl Trait`
- `fn iter_mut(self: & mut Self) -> impl Trait`
- `fn as_slice(self: &Self) -> &[Instance]`
- `fn zero_value(ty: &Type, n: usize) -> Result<Self, crate::Error>` - Zero-value initialize an `array` instance.
- `fn storable_zero_value(ty: &Type, n: usize) -> Result<Self, crate::Error>` - See [`Instance::storable_zero_value`].

**Trait Implementations:**

- **Ty**
  - `fn ty(self: &Self) -> Type`
  - `fn inner_ty(self: &Self) -> Type`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Convert**
  - `fn convert_to(self: &Self, ty: &Type) -> Option<Self>`
  - `fn convert_inner_to(self: &Self, ty: &Type) -> Option<Self>`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## wgsl_types::inst::AtomicInstance

*Struct*

`atomic<T>` Instance.

Reference: <https://www.w3.org/TR/WGSL/#atomic-types>

**Methods:**

- `fn new(inst: Instance) -> Self` - # Panics
- `fn inner(self: &Self) -> &Instance`
- `fn inner_mut(self: & mut Self) -> & mut Instance`
- `fn storable_zero_value(ty: &Type) -> Result<Self, crate::Error>` - See [`Instance::storable_zero_value`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ty**
  - `fn ty(self: &Self) -> Type`
  - `fn inner_ty(self: &Self) -> Type`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_types::inst::Instance

*Enum*

Instance of a plain type.

Reference: <https://www.w3.org/TR/WGSL/#plain-types-section>

**Variants:**
- `Literal(LiteralInstance)`
- `Struct(StructInstance)`
- `Array(ArrayInstance)`
- `Vec(VecInstance)`
- `Mat(MatInstance)`
- `Ptr(PtrInstance)`
- `Ref(RefInstance)`
- `Atomic(AtomicInstance)`
- `Opaque(crate::Type)` - This variant is used to refer to currently unreachable instances, including

**Methods:**

- `fn op_not(self: &Self) -> Result<Self, crate::Error>`
- `fn view(self: &Self, view: &MemView) -> Result<&Instance, crate::Error>` - Get an instance representing a memory view.
- `fn view_mut(self: & mut Self, view: &MemView) -> Result<& mut Instance, crate::Error>` - Get an instance representing a memory view.
- `fn write(self: & mut Self, value: Instance) -> Result<Instance, crate::Error>` - Mutate the instance.
- `fn zero_value(ty: &Type) -> Result<Self, crate::Error>` - Zero-value initialize an instance of a given type.
- `fn storable_zero_value(ty: &Type) -> Result<Self, crate::Error>` - For types that are not *constructible*, but are *storable*, there is no zero-value,
- `fn op_neg(self: &Self) -> Result<Self, crate::Error>`
- `fn op_or(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_and(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_add(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_sub(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_mul(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_div(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_rem(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_bitnot(self: &Self) -> Result<Self, crate::Error>`
- `fn op_bitor(self: &Self, rhs: &Self) -> Result<Self, crate::Error>` - Note: this is both the "bitwise OR" and "logical OR" operator.
- `fn op_bitand(self: &Self, rhs: &Self) -> Result<Self, crate::Error>` - Note: this is both the "bitwise AND" and "logical AND" operator.
- `fn op_bitxor(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_shl(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_shr(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn to_buffer(self: &Self) -> Option<Vec<u8>>` - Memory representation of host-shareable instances.
- `fn from_buffer(buf: &[u8], ty: &Type) -> Option<Self>` - Load an instance from a byte buffer.
- `fn op_ref(self: &Self) -> Result<Instance, crate::Error>`
- `fn op_deref(self: &Self) -> Result<Instance, crate::Error>`
- `fn is_convertible_to(self: &Self, ty: &Type) -> bool`
- `fn loaded(self: Self) -> Result<Self, Error>` - Apply the load rule.
- `fn op_eq(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_ne(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_lt(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_le(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_gt(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_ge(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn unwrap_literal(self: Self) -> LiteralInstance`
- `fn unwrap_literal_ref(self: &Self) -> &LiteralInstance`
- `fn unwrap_vec(self: Self) -> VecInstance`
- `fn unwrap_vec_ref(self: &Self) -> &VecInstance`
- `fn unwrap_vec_mut(self: & mut Self) -> & mut VecInstance`

**Trait Implementations:**

- **Convert**
  - `fn convert_to(self: &Self, ty: &Type) -> Option<Self>`
  - `fn convert_inner_to(self: &Self, ty: &Type) -> Option<Self>`
- **From**
  - `fn from(value: f32) -> Self`
- **From**
  - `fn from(value: i64) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: RefInstance) -> Self`
- **Ty**
  - `fn ty(self: &Self) -> Type`
  - `fn inner_ty(self: &Self) -> Type`
- **From**
  - `fn from(value: ArrayInstance) -> Self`
- **From**
  - `fn from(value: u32) -> Self`
- **From**
  - `fn from(value: bool) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **From**
  - `fn from(value: PtrInstance) -> Self`
- **From**
  - `fn from(value: StructInstance) -> Self`
- **From**
  - `fn from(value: i32) -> Self`
- **From**
  - `fn from(value: Type) -> Self`
- **From**
  - `fn from(value: MatInstance) -> Self`
- **From**
  - `fn from(value: LiteralInstance) -> Self`
- **From**
  - `fn from(value: f64) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: AtomicInstance) -> Self`
- **From**
  - `fn from(value: VecInstance) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_types::inst::LiteralInstance

*Enum*

Instance of a numeric literal type.

**Variants:**
- `Bool(bool)`
- `AbstractInt(i64)`
- `AbstractFloat(f64)`
- `I32(i32)`
- `U32(u32)`
- `F32(f32)`
- `F16(crate::f16)`
- `I64(i64)`
- `U64(u64)`
- `F64(f64)`

**Methods:**

- `fn op_bitnot(self: &Self) -> Result<Self, crate::Error>`
- `fn op_bitor(self: &Self, rhs: &Self) -> Result<Self, crate::Error>` - Note: this is both the "bitwise OR" and "logical OR" operator.
- `fn op_bitand(self: &Self, rhs: &Self) -> Result<Self, crate::Error>` - Note: this is both the "bitwise AND" and "logical AND" operator.
- `fn op_bitxor(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_shl(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_shr(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn is_infinite(self: &Self) -> bool`
- `fn is_finite(self: &Self) -> bool`
- `fn unwrap_bool(self: Self) -> bool`
- `fn unwrap_abstract_int(self: Self) -> i64`
- `fn unwrap_abstract_float(self: Self) -> f64`
- `fn unwrap_i32(self: Self) -> i32`
- `fn unwrap_u32(self: Self) -> u32`
- `fn unwrap_f32(self: Self) -> f32`
- `fn unwrap_f16(self: Self) -> f16`
- `fn unwrap_i64(self: Self) -> i64`
- `fn unwrap_u64(self: Self) -> u64`
- `fn unwrap_f64(self: Self) -> f64`
- `fn op_not(self: &Self) -> Result<Self, crate::Error>`
- `fn op_eq(self: &Self, rhs: &Self) -> Result<bool, crate::Error>`
- `fn op_ne(self: &Self, rhs: &Self) -> Result<bool, crate::Error>`
- `fn op_lt(self: &Self, rhs: &Self) -> Result<bool, crate::Error>`
- `fn op_le(self: &Self, rhs: &Self) -> Result<bool, crate::Error>`
- `fn op_gt(self: &Self, rhs: &Self) -> Result<bool, crate::Error>`
- `fn op_ge(self: &Self, rhs: &Self) -> Result<bool, crate::Error>`
- `fn zero_value(ty: &Type) -> Result<Self, crate::Error>` - The zero-value constructor.
- `fn op_neg(self: &Self) -> Result<Self, crate::Error>`
- `fn op_or(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_and(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_add(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_sub(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_mul(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_div(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_rem(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_add_vec(self: &Self, rhs: &VecInstance, stage: ShaderStage) -> Result<VecInstance, crate::Error>`
- `fn op_sub_vec(self: &Self, rhs: &VecInstance, stage: ShaderStage) -> Result<VecInstance, crate::Error>`
- `fn op_mul_vec(self: &Self, rhs: &VecInstance, stage: ShaderStage) -> Result<VecInstance, crate::Error>`
- `fn op_div_vec(self: &Self, rhs: &VecInstance, stage: ShaderStage) -> Result<VecInstance, crate::Error>`
- `fn op_rem_vec(self: &Self, rhs: &VecInstance, stage: ShaderStage) -> Result<VecInstance, crate::Error>`
- `fn op_mul_mat(self: &Self, rhs: &MatInstance, stage: ShaderStage) -> Result<MatInstance, crate::Error>`

**Traits:** Copy

**Trait Implementations:**

- **From**
  - `fn from(value: f16) -> Self`
- **From**
  - `fn from(value: f64) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: f32) -> Self`
- **From**
  - `fn from(value: i64) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **From**
  - `fn from(value: u32) -> Self`
- **From**
  - `fn from(value: bool) -> Self`
- **Convert**
  - `fn convert_to(self: &Self, ty: &Type) -> Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ty**
  - `fn ty(self: &Self) -> Type`
- **From**
  - `fn from(value: i32) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_types::inst::MatInstance

*Struct*

Instance of a `matCxR<T>` type.

Reference: <https://www.w3.org/TR/WGSL/#matrix-types>

**Methods:**

- `fn from_cols(components: Vec<Instance>) -> Self` - Construct a `mat` from column vectors.
- `fn r(self: &Self) -> usize` - The row count.
- `fn c(self: &Self) -> usize` - The column count.
- `fn col(self: &Self, i: usize) -> Option<&Instance>` - Get a column vector.
- `fn col_mut(self: & mut Self, i: usize) -> Option<& mut Instance>` - Get a column vector.
- `fn get(self: &Self, col: usize, row: usize) -> Option<&Instance>` - Get a component.
- `fn get_mut(self: & mut Self, i: usize, j: usize) -> Option<& mut Instance>` - Get a component.
- `fn iter_cols(self: &Self) -> impl Trait`
- `fn iter_cols_mut(self: & mut Self) -> impl Trait`
- `fn iter(self: &Self) -> impl Trait`
- `fn iter_mut(self: & mut Self) -> impl Trait`
- `fn zero_value(c: u8, r: u8, ty: &Type) -> Result<Self, crate::Error>` - Zero-value initialize a `mat` instance.
- `fn op_add(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_sub(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_mul_sca(self: &Self, rhs: &LiteralInstance, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_mul_vec(self: &Self, rhs: &VecInstance, stage: ShaderStage) -> Result<VecInstance, crate::Error>`
- `fn op_mul(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn transpose(self: &Self) -> MatInstance` - Warning, this function does not check operand types

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Ty**
  - `fn ty(self: &Self) -> Type`
  - `fn inner_ty(self: &Self) -> Type`
- **Convert**
  - `fn convert_to(self: &Self, ty: &Type) -> Option<Self>`
  - `fn convert_inner_to(self: &Self, ty: &Type) -> Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgsl_types::inst::MemView

*Enum*

Path to a memory view of an instance.

See [Instance::view]

**Variants:**
- `Whole` - View the whole instance.
- `Member(String, Box<MemView>)` - Access a `struct` member or `vec` component.
- `Index(usize, Box<MemView>)` - Access an `array`, `vec` or `mat` component.

**Methods:**

- `fn append_member(self: & mut Self, comp: String)`
- `fn append_index(self: & mut Self, index: usize)`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_types::inst::PtrInstance

*Struct*

Instance of a `ptr<AS,T,AM>` type.

Reference: <https://www.w3.org/TR/WGSL/#ref-ptr-types>

**Fields:**
- `ptr: RefInstance`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ty**
  - `fn ty(self: &Self) -> Type`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **From**
  - `fn from(r: RefInstance) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_types::inst::RefInstance

*Struct*

Instance of a `ref<AS,T,AM>` type.

Reference: <https://www.w3.org/TR/WGSL/#ref-ptr-types>

**Fields:**
- `ty: crate::Type` - Inner type
- `space: crate::AddressSpace`
- `access: crate::AccessMode`
- `view: MemView`
- `ptr: std::rc::Rc<std::RefCell<Instance>>`

**Methods:**

- `fn view_member(self: &Self, comp: String) -> Result<Self, crate::Error>` - Get a reference to a `struct` or `vec` member.
- `fn view_index(self: &Self, index: usize) -> Result<Self, crate::Error>` - Get a reference to an `array`, `vec` or `mat` component.
- `fn read<'a>(self: &'a Self) -> Result<Ref<'a, Instance>, crate::Error>`
- `fn write(self: &Self, value: Instance) -> Result<(), crate::Error>`
- `fn read_write<'a>(self: &'a Self) -> Result<RefMut<'a, Instance>, crate::Error>`
- `fn new(inst: Instance, space: AddressSpace, access: AccessMode) -> Self`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(p: PtrInstance) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ty**
  - `fn ty(self: &Self) -> Type`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_types::inst::StructInstance

*Struct*

Instance of a `struct` type.

Reference: <https://www.w3.org/TR/WGSL/#struct-types>

**Fields:**
- `ty: crate::StructType`
- `members: Vec<Instance>`

**Methods:**

- `fn new(ty: StructType, members: Vec<Instance>) -> Self` - Create a `struct` instance.
- `fn member(self: &Self, name: &str) -> Option<&Instance>` - Get a `struct` member value by name.
- `fn member_mut(self: & mut Self, name: &str) -> Option<& mut Instance>` - Get a `struct` member value by name.
- `fn zero_value(s: &StructType) -> Result<Self, crate::Error>` - Zero-value initialize a `struct` instance.
- `fn storable_zero_value(s: &StructType) -> Result<Self, crate::Error>` - See [`Instance::storable_zero_value`].

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ty**
  - `fn ty(self: &Self) -> Type`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Convert**
  - `fn convert_to(self: &Self, ty: &Type) -> Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_types::inst::VecInstance

*Struct*

Instance of a `vecN<T>` type.

Reference: <https://www.w3.org/TR/WGSL/#vector-types>

**Methods:**

- `fn op_eq(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_ne(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_lt(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_le(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_gt(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_ge(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn dot(self: &Self, rhs: &VecInstance, stage: ShaderStage) -> Result<LiteralInstance, crate::Error>` - Warning, this function does not check operand types
- `fn op_neg(self: &Self) -> Result<Self, crate::Error>`
- `fn op_add(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_sub(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_mul(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_div(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_rem(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_add_sca(self: &Self, rhs: &LiteralInstance, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_sub_sca(self: &Self, rhs: &LiteralInstance, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_mul_sca(self: &Self, rhs: &LiteralInstance, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_div_sca(self: &Self, rhs: &LiteralInstance, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_rem_sca(self: &Self, rhs: &LiteralInstance, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_mul_mat(self: &Self, rhs: &MatInstance, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn new(components: Vec<Instance>) -> Self` - Construct a `vec`.
- `fn n(self: &Self) -> usize` - The component count.
- `fn get(self: &Self, i: usize) -> Option<&Instance>` - Get a component by index.
- `fn get_mut(self: & mut Self, i: usize) -> Option<& mut Instance>` - Get a component by index.
- `fn iter(self: &Self) -> impl Trait`
- `fn iter_mut(self: & mut Self) -> impl Trait`
- `fn as_slice(self: &Self) -> &[Instance]`
- `fn op_bitnot(self: &Self) -> Result<Self, crate::Error>`
- `fn op_bitor(self: &Self, rhs: &Self) -> Result<Self, crate::Error>` - Note: this is both the "bitwise OR" and "logical OR" operator.
- `fn op_bitand(self: &Self, rhs: &Self) -> Result<Self, crate::Error>` - Note: this is both the "bitwise AND" and "logical AND" operator.
- `fn op_bitxor(self: &Self, rhs: &Self) -> Result<Self, crate::Error>`
- `fn op_shl(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_shr(self: &Self, rhs: &Self, stage: ShaderStage) -> Result<Self, crate::Error>`
- `fn op_not(self: &Self) -> Result<Self, crate::Error>`
- `fn zero_value(n: u8, ty: &Type) -> Result<Self, crate::Error>` - Zero-value initialize a `vec` instance.

**Trait Implementations:**

- **From**
  - `fn from(components: [T; 2]) -> Self`
- **Convert**
  - `fn convert_to(self: &Self, ty: &Type) -> Option<Self>`
  - `fn convert_inner_to(self: &Self, ty: &Type) -> Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(components: [T; 4]) -> Self`
- **Ty**
  - `fn ty(self: &Self) -> Type`
  - `fn inner_ty(self: &Self) -> Type`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **From**
  - `fn from(components: [T; 3]) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



