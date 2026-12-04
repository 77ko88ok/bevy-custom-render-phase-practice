**naga > valid > function**

# Module: valid::function

## Contents

**Enums**

- [`AtomicError`](#atomicerror)
- [`CallError`](#callerror)
- [`FunctionError`](#functionerror)
- [`LocalVariableError`](#localvariableerror)
- [`SubgroupError`](#subgrouperror)

---

## naga::valid::function::AtomicError

*Enum*

**Variants:**
- `InvalidPointer(crate::arena::Handle<crate::Expression>)`
- `InvalidAddressSpace(crate::AddressSpace)`
- `InvalidOperand(crate::arena::Handle<crate::Expression>)`
- `InvalidOperator(crate::AtomicFunction)`
- `InvalidResultExpression(crate::arena::Handle<crate::Expression>)`
- `ResultExpressionExchange(crate::arena::Handle<crate::Expression>)`
- `ResultExpressionNotExchange(crate::arena::Handle<crate::Expression>)`
- `ResultTypeMismatch(crate::arena::Handle<crate::Expression>)`
- `MissingReturnValue`
- `MissingCapability(super::Capabilities)`
- `ResultAlreadyPopulated(crate::arena::Handle<crate::Expression>)`



## naga::valid::function::CallError

*Enum*

**Variants:**
- `Argument{ index: usize, source: super::ExpressionError }`
- `ResultAlreadyInScope(crate::arena::Handle<crate::Expression>)`
- `ResultAlreadyPopulated(crate::arena::Handle<crate::Expression>)`
- `ArgumentCount{ required: usize, seen: usize }`
- `ArgumentType{ index: usize, required: crate::arena::Handle<crate::Type>, seen_expression: crate::arena::Handle<crate::Expression> }`
- `ExpressionMismatch(Option<crate::arena::Handle<crate::Expression>>)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



## naga::valid::function::FunctionError

*Enum*

**Variants:**
- `Expression{ handle: crate::arena::Handle<crate::Expression>, source: super::ExpressionError }`
- `ExpressionAlreadyInScope(crate::arena::Handle<crate::Expression>)`
- `LocalVariable{ handle: crate::arena::Handle<crate::LocalVariable>, name: alloc::string::String, source: LocalVariableError }`
- `InvalidArgumentType{ index: usize, name: alloc::string::String }`
- `NonConstructibleReturnType`
- `InvalidArgumentPointerSpace{ index: usize, name: alloc::string::String, space: crate::AddressSpace }`
- `BreakOutsideOfLoopOrSwitch`
- `ContinueOutsideOfLoop`
- `InvalidReturnSpot`
- `InvalidReturnType{ expression: Option<crate::arena::Handle<crate::Expression>>, expected_ty: Option<crate::arena::Handle<crate::Type>> }`
- `InvalidIfType(crate::arena::Handle<crate::Expression>)`
- `InvalidSwitchType(crate::arena::Handle<crate::Expression>)`
- `ConflictingSwitchCase(crate::SwitchValue)`
- `ConflictingCaseType`
- `MissingDefaultCase`
- `MultipleDefaultCases`
- `LastCaseFallTrough`
- `InvalidStorePointer(crate::arena::Handle<crate::Expression>)`
- `InvalidStoreTexture{ actual: crate::arena::Handle<crate::Expression>, actual_ty: crate::TypeInner }`
- `InvalidStoreValue{ actual: crate::arena::Handle<crate::Expression>, actual_ty: crate::TypeInner, expected_ty: crate::TypeInner }`
- `InvalidStoreTypes{ pointer: crate::arena::Handle<crate::Expression>, value: crate::arena::Handle<crate::Expression> }`
- `InvalidImageStore(super::ExpressionError)`
- `InvalidImageAtomic(super::ExpressionError)`
- `InvalidImageAtomicFunction(crate::AtomicFunction)`
- `InvalidImageAtomicValue(crate::arena::Handle<crate::Expression>)`
- `InvalidCall{ function: crate::arena::Handle<crate::Function>, error: CallError }`
- `InvalidAtomic(AtomicError)`
- `InvalidRayQueryExpression(crate::arena::Handle<crate::Expression>)`
- `InvalidAccelerationStructure(crate::arena::Handle<crate::Expression>)`
- `MissingAccelerationStructureVertexReturn(crate::arena::Handle<crate::Expression>, crate::arena::Handle<crate::Expression>)`
- `MissingRayQueryVertexReturn(crate::arena::Handle<crate::Expression>)`
- `InvalidRayDescriptor(crate::arena::Handle<crate::Expression>)`
- `InvalidRayQueryType(crate::arena::Handle<crate::Type>)`
- `InvalidHitDistanceType(crate::arena::Handle<crate::Expression>)`
- `MissingCapability(super::Capabilities)`
- `NonUniformControlFlow(super::UniformityRequirements, crate::arena::Handle<crate::Expression>, super::UniformityDisruptor)`
- `PipelineInputRegularFunction{ name: alloc::string::String }`
- `PipelineOutputRegularFunction`
- `NonUniformWorkgroupUniformLoad(super::UniformityDisruptor)`
- `WorkgroupUniformLoadExpressionMismatch(crate::arena::Handle<crate::Expression>)`
- `WorkgroupUniformLoadInvalidPointer(crate::arena::Handle<crate::Expression>)`
- `InvalidSubgroup(SubgroupError)`
- `InvalidCooperativeStoreTarget(crate::arena::Handle<crate::Expression>)`
- `InvalidCooperativeDataPointer(crate::arena::Handle<crate::Expression>)`
- `EmitResult(crate::arena::Handle<crate::Expression>)`
- `UnvisitedExpression(crate::arena::Handle<crate::Expression>)`
- `InvalidMeshFunctionCall(crate::arena::Handle<crate::Expression>)`
- `ConflictingMeshOutputTypes(crate::arena::Handle<crate::Expression>, crate::arena::Handle<crate::Expression>)`
- `ConflictingTaskPayloadVariables(crate::arena::Handle<crate::Expression>, crate::arena::Handle<crate::Expression>)`
- `InvalidMeshShaderOutputType(crate::arena::Handle<crate::Expression>)`
- `InvalidPayloadType`
- `InvalidPayloadAddressSpace(crate::AddressSpace)`
- `MismatchedPayloadType(crate::arena::Handle<crate::Type>, crate::arena::Handle<crate::Type>)`
- `PayloadPointerNotGlobal`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: SubgroupError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::valid::function::LocalVariableError

*Enum*

**Variants:**
- `InvalidType(crate::arena::Handle<crate::Type>)`
- `InitializerType`
- `NonConstOrOverrideInitializer`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::valid::function::SubgroupError

*Enum*

**Variants:**
- `InvalidOperand(crate::arena::Handle<crate::Expression>)`
- `ResultTypeMismatch(crate::arena::Handle<crate::Expression>)`
- `UnsupportedOperation(super::SubgroupOperationSet)`
- `UnknownOperation`
- `InvalidInvocationIdExprType(crate::arena::Handle<crate::Expression>)`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



