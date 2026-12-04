**wgsl_parse > syntax**

# Module: syntax

## Contents

**Structs**

- [`AssignmentStatement`](#assignmentstatement)
- [`BinaryExpression`](#binaryexpression)
- [`BreakIfStatement`](#breakifstatement)
- [`BreakStatement`](#breakstatement)
- [`CompoundGlobalDeclaration`](#compoundglobaldeclaration) - WESL extension
- [`CompoundStatement`](#compoundstatement)
- [`ConstAssert`](#constassert)
- [`ContinueStatement`](#continuestatement)
- [`ContinuingStatement`](#continuingstatement)
- [`CustomAttribute`](#customattribute)
- [`Declaration`](#declaration)
- [`DecrementStatement`](#decrementstatement)
- [`DiagnosticAttribute`](#diagnosticattribute)
- [`DiagnosticDirective`](#diagnosticdirective)
- [`DiscardStatement`](#discardstatement)
- [`ElseClause`](#elseclause)
- [`ElseIfClause`](#elseifclause)
- [`EnableDirective`](#enabledirective)
- [`ForStatement`](#forstatement)
- [`FormalParameter`](#formalparameter)
- [`Function`](#function)
- [`FunctionCall`](#functioncall)
- [`FunctionCallStatement`](#functioncallstatement)
- [`Ident`](#ident) - Identifiers correspond to WGSL `ident` syntax node, except that they have several
- [`IfClause`](#ifclause)
- [`IfStatement`](#ifstatement)
- [`Import`](#import) - WESL imports extension
- [`ImportItem`](#importitem) - WESL imports extension
- [`ImportStatement`](#importstatement) - WESL imports extension
- [`IncrementStatement`](#incrementstatement)
- [`IndexingExpression`](#indexingexpression)
- [`InterpolateAttribute`](#interpolateattribute)
- [`LoopStatement`](#loopstatement)
- [`ModulePath`](#modulepath) - WESL imports extension
- [`NamedComponentExpression`](#namedcomponentexpression)
- [`ParenthesizedExpression`](#parenthesizedexpression)
- [`RequiresDirective`](#requiresdirective)
- [`ReturnStatement`](#returnstatement)
- [`Struct`](#struct)
- [`StructMember`](#structmember)
- [`SwitchClause`](#switchclause)
- [`SwitchStatement`](#switchstatement)
- [`TemplateArg`](#templatearg)
- [`TranslationUnit`](#translationunit)
- [`TypeAlias`](#typealias)
- [`TypeConstraint`](#typeconstraint)
- [`TypeExpression`](#typeexpression)
- [`UnaryExpression`](#unaryexpression)
- [`WhileStatement`](#whilestatement)
- [`WorkgroupSizeAttribute`](#workgroupsizeattribute)

**Enums**

- [`Attribute`](#attribute)
- [`CaseSelector`](#caseselector)
- [`DeclarationKind`](#declarationkind)
- [`Expression`](#expression)
- [`GlobalDeclaration`](#globaldeclaration)
- [`GlobalDirective`](#globaldirective)
- [`ImportContent`](#importcontent) - WESL imports extension
- [`LiteralExpression`](#literalexpression)
- [`PathOrigin`](#pathorigin) - WESL imports extension
- [`Statement`](#statement)
- [`Visibility`](#visibility) - WESL visibility extension

**Type Aliases**

- [`AttributeNode`](#attributenode)
- [`Attributes`](#attributes)
- [`ConstAssertStatement`](#constassertstatement)
- [`DeclarationStatement`](#declarationstatement)
- [`ExpressionNode`](#expressionnode)
- [`FunctionCallExpression`](#functioncallexpression)
- [`GlobalDeclarationNode`](#globaldeclarationnode)
- [`StatementNode`](#statementnode)
- [`StructMemberNode`](#structmembernode)
- [`TemplateArgs`](#templateargs)

---

## wgsl_parse::syntax::AssignmentStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `operator: AssignmentOperator`
- `lhs: ExpressionNode`
- `rhs: ExpressionNode`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::Attribute

*Enum*

**Variants:**
- `Align(ExpressionNode)`
- `Binding(ExpressionNode)`
- `BlendSrc(ExpressionNode)`
- `Builtin(BuiltinValue)`
- `Const`
- `Diagnostic(DiagnosticAttribute)`
- `Group(ExpressionNode)`
- `Id(ExpressionNode)`
- `Interpolate(InterpolateAttribute)`
- `Invariant`
- `Location(ExpressionNode)`
- `MustUse`
- `Size(ExpressionNode)`
- `WorkgroupSize(WorkgroupSizeAttribute)`
- `Vertex`
- `Fragment`
- `Compute`
- `If(ExpressionNode)` - WESL extension
- `Elif(ExpressionNode)` - WESL extension
- `Else` - WESL extension
- `Task` - Naga extension
- `Payload(ExpressionNode)` - Naga extension
- `Mesh(ExpressionNode)` - Naga extension
- `RayGeneration` - Naga extension
- `AnyHit` - Naga extension
- `ClosestHit` - Naga extension
- `Miss` - Naga extension
- `IncomingPayload(ExpressionNode)` - Naga extension
- `EarlyDepthTest(Option<ConservativeDepth>)` - Naga extension
- `Custom(CustomAttribute)`

**Methods:**

- `fn is_align(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_binding(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_blend_src(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_builtin(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_const(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_diagnostic(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_group(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_id(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_interpolate(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_invariant(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_location(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_must_use(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_size(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_workgroup_size(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_vertex(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_fragment(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_compute(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_if(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_elif(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_else(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_task(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_payload(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_mesh(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_ray_generation(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_any_hit(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_closest_hit(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_miss(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_incoming_payload(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_early_depth_test(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_custom(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn unwrap_align(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Align` variant.
- `fn unwrap_binding(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Binding` variant.
- `fn unwrap_blend_src(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::BlendSrc` variant.
- `fn unwrap_builtin(self: Self) -> BuiltinValue` - Unwraps this value to the `Attribute::Builtin` variant.
- `fn unwrap_const(self: Self)` - Unwraps this value to the `Attribute::Const` variant.
- `fn unwrap_diagnostic(self: Self) -> DiagnosticAttribute` - Unwraps this value to the `Attribute::Diagnostic` variant.
- `fn unwrap_group(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Group` variant.
- `fn unwrap_id(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Id` variant.
- `fn unwrap_interpolate(self: Self) -> InterpolateAttribute` - Unwraps this value to the `Attribute::Interpolate` variant.
- `fn unwrap_invariant(self: Self)` - Unwraps this value to the `Attribute::Invariant` variant.
- `fn unwrap_location(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Location` variant.
- `fn unwrap_must_use(self: Self)` - Unwraps this value to the `Attribute::MustUse` variant.
- `fn unwrap_size(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Size` variant.
- `fn unwrap_workgroup_size(self: Self) -> WorkgroupSizeAttribute` - Unwraps this value to the `Attribute::WorkgroupSize` variant.
- `fn unwrap_vertex(self: Self)` - Unwraps this value to the `Attribute::Vertex` variant.
- `fn unwrap_fragment(self: Self)` - Unwraps this value to the `Attribute::Fragment` variant.
- `fn unwrap_compute(self: Self)` - Unwraps this value to the `Attribute::Compute` variant.
- `fn unwrap_if(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::If` variant.
- `fn unwrap_elif(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Elif` variant.
- `fn unwrap_else(self: Self)` - Unwraps this value to the `Attribute::Else` variant.
- `fn unwrap_task(self: Self)` - Unwraps this value to the `Attribute::Task` variant.
- `fn unwrap_payload(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Payload` variant.
- `fn unwrap_mesh(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::Mesh` variant.
- `fn unwrap_ray_generation(self: Self)` - Unwraps this value to the `Attribute::RayGeneration` variant.
- `fn unwrap_any_hit(self: Self)` - Unwraps this value to the `Attribute::AnyHit` variant.
- `fn unwrap_closest_hit(self: Self)` - Unwraps this value to the `Attribute::ClosestHit` variant.
- `fn unwrap_miss(self: Self)` - Unwraps this value to the `Attribute::Miss` variant.
- `fn unwrap_incoming_payload(self: Self) -> ExpressionNode` - Unwraps this value to the `Attribute::IncomingPayload` variant.
- `fn unwrap_early_depth_test(self: Self) -> Option<ConservativeDepth>` - Unwraps this value to the `Attribute::EarlyDepthTest` variant.
- `fn unwrap_custom(self: Self) -> CustomAttribute` - Unwraps this value to the `Attribute::Custom` variant.
- `fn is_entry_point(self: &Self) -> bool`
- `fn is_condcomp(self: &Self) -> bool`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: CustomAttribute) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(value: DiagnosticAttribute) -> Self`
- **From**
  - `fn from(value: BuiltinValue) -> Self`
- **From**
  - `fn from(value: WorkgroupSizeAttribute) -> Self`
- **From**
  - `fn from(value: InterpolateAttribute) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_parse::syntax::AttributeNode

*Type Alias*: `Spanned<Attribute>`



## wgsl_parse::syntax::Attributes

*Type Alias*: `Vec<AttributeNode>`



## wgsl_parse::syntax::BinaryExpression

*Struct*

**Fields:**
- `operator: BinaryOperator`
- `left: ExpressionNode`
- `right: ExpressionNode`

**Traits:** SyntaxNode

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::BreakIfStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `expression: ExpressionNode`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::BreakStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::CaseSelector

*Enum*

**Variants:**
- `Default`
- `Expression(ExpressionNode)`

**Methods:**

- `fn is_default(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_expression(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn unwrap_default(self: Self)` - Unwraps this value to the `CaseSelector::Default` variant.
- `fn unwrap_expression(self: Self) -> ExpressionNode` - Unwraps this value to the `CaseSelector::Expression` variant.

**Trait Implementations:**

- **From**
  - `fn from(value: ExpressionNode) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::CompoundGlobalDeclaration

*Struct*

WESL extension

**Fields:**
- `attributes: Attributes`
- `body: Vec<GlobalDeclarationNode>`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgsl_parse::syntax::CompoundStatement

*Struct*

**Fields:**
- `attributes: Attributes`
- `statements: Vec<StatementNode>`

**Methods:**

- `fn remove_voids(self: & mut Self)` - Remove all [`Statement::Void`]

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::ConstAssert

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `expression: ExpressionNode`

**Methods:**

- `fn new(expression: Expression) -> Self`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_parse::syntax::ConstAssertStatement

*Type Alias*: `ConstAssert`



## wgsl_parse::syntax::ContinueStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::ContinuingStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `body: CompoundStatement`
- `break_if: Option<BreakIfStatement>` - a BreakIfStatement can only appear inside a ContinuingStatement body, therefore it

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::CustomAttribute

*Struct*

**Fields:**
- `name: String`
- `arguments: Option<Vec<ExpressionNode>>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::Declaration

*Struct*

**Fields:**
- `attributes: Attributes`
- `visibility: Visibility`
- `kind: DeclarationKind`
- `ident: Ident`
- `ty: Option<TypeExpression>`
- `initializer: Option<ExpressionNode>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SyntaxNode**
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::DeclarationKind

*Enum*

**Variants:**
- `Const`
- `Override`
- `Let`
- `Var(Option<(AddressSpace, Option<AccessMode>)>)`

**Methods:**

- `fn is_const(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_override(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_let(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_var(self: &Self) -> bool` - Returns `true` if this value is of type `

**Traits:** Eq, Copy

**Trait Implementations:**

- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::DeclarationStatement

*Type Alias*: `Declaration`



## wgsl_parse::syntax::DecrementStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `expression: ExpressionNode`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::DiagnosticAttribute

*Struct*

**Fields:**
- `severity: DiagnosticSeverity`
- `rule: String`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::DiagnosticDirective

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `severity: DiagnosticSeverity`
- `rule_name: String`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::DiscardStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::ElseClause

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `body: CompoundStatement`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgsl_parse::syntax::ElseIfClause

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `expression: ExpressionNode`
- `body: CompoundStatement`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_parse::syntax::EnableDirective

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `extensions: Vec<String>`

**Trait Implementations:**

- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::Expression

*Enum*

**Variants:**
- `Literal(LiteralExpression)`
- `Parenthesized(ParenthesizedExpression)`
- `NamedComponent(NamedComponentExpression)`
- `Indexing(IndexingExpression)`
- `Unary(UnaryExpression)`
- `Binary(BinaryExpression)`
- `FunctionCall(FunctionCallExpression)`
- `TypeOrIdentifier(TypeExpression)`

**Methods:**

- `fn unwrap_literal(self: Self) -> LiteralExpression` - Unwraps this value to the `Expression::Literal` variant.
- `fn unwrap_parenthesized(self: Self) -> ParenthesizedExpression` - Unwraps this value to the `Expression::Parenthesized` variant.
- `fn unwrap_named_component(self: Self) -> NamedComponentExpression` - Unwraps this value to the `Expression::NamedComponent` variant.
- `fn unwrap_indexing(self: Self) -> IndexingExpression` - Unwraps this value to the `Expression::Indexing` variant.
- `fn unwrap_unary(self: Self) -> UnaryExpression` - Unwraps this value to the `Expression::Unary` variant.
- `fn unwrap_binary(self: Self) -> BinaryExpression` - Unwraps this value to the `Expression::Binary` variant.
- `fn unwrap_function_call(self: Self) -> FunctionCallExpression` - Unwraps this value to the `Expression::FunctionCall` variant.
- `fn unwrap_type_or_identifier(self: Self) -> TypeExpression` - Unwraps this value to the `Expression::TypeOrIdentifier` variant.
- `fn is_literal(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_parenthesized(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_named_component(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_indexing(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_unary(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_binary(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_function_call(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_type_or_identifier(self: &Self) -> bool` - Returns `true` if this value is of type `

**Traits:** SyntaxNode

**Trait Implementations:**

- **From**
  - `fn from(value: UnaryExpression) -> Self`
- **From**
  - `fn from(value: i32) -> Self`
- **From**
  - `fn from(value: LiteralExpression) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: IndexingExpression) -> Self`
- **From**
  - `fn from(value: f64) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(value: Ident) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: FunctionCallExpression) -> Self`
- **From**
  - `fn from(value: f32) -> Self`
- **From**
  - `fn from(value: NamedComponentExpression) -> Self`
- **From**
  - `fn from(value: i64) -> Self`
- **From**
  - `fn from(value: TypeExpression) -> Self`
- **FromStr**
  - `fn from_str(source: &str) -> Result<Self, <Self as >::Err>`
- **From**
  - `fn from(value: BinaryExpression) -> Self`
- **From**
  - `fn from(value: u32) -> Self`
- **From**
  - `fn from(value: ParenthesizedExpression) -> Self`
- **From**
  - `fn from(value: bool) -> Self`



## wgsl_parse::syntax::ExpressionNode

*Type Alias*: `Spanned<Expression>`



## wgsl_parse::syntax::ForStatement

*Struct*

**Fields:**
- `attributes: Attributes`
- `initializer: Option<StatementNode>`
- `condition: Option<ExpressionNode>`
- `update: Option<StatementNode>`
- `body: CompoundStatement`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::FormalParameter

*Struct*

**Fields:**
- `attributes: Attributes`
- `ident: Ident`
- `ty: TypeExpression`

**Methods:**

- `fn new(ident: Ident, ty: TypeExpression) -> Self`

**Trait Implementations:**

- **SyntaxNode**
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::Function

*Struct*

**Fields:**
- `attributes: Attributes`
- `visibility: Visibility`
- `ident: Ident`
- `parameters: Vec<FormalParameter>`
- `return_attributes: Attributes`
- `return_type: Option<TypeExpression>`
- `body: CompoundStatement`

**Methods:**

- `fn new(ident: Ident) -> Self`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::FunctionCall

*Struct*

**Fields:**
- `ty: TypeExpression`
- `arguments: Vec<ExpressionNode>`

**Traits:** SyntaxNode

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::FunctionCallExpression

*Type Alias*: `FunctionCall`



## wgsl_parse::syntax::FunctionCallStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `call: FunctionCall`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(call: FunctionCall) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::GlobalDeclaration

*Enum*

**Variants:**
- `Void`
- `Declaration(Declaration)`
- `TypeAlias(TypeAlias)`
- `Struct(Struct)`
- `Function(Function)`
- `ConstAssert(ConstAssert)`
- `Compound(CompoundGlobalDeclaration)` - WESL extension

**Methods:**

- `fn unwrap_void(self: Self)` - Unwraps this value to the `GlobalDeclaration::Void` variant.
- `fn unwrap_declaration(self: Self) -> Declaration` - Unwraps this value to the `GlobalDeclaration::Declaration` variant.
- `fn unwrap_type_alias(self: Self) -> TypeAlias` - Unwraps this value to the `GlobalDeclaration::TypeAlias` variant.
- `fn unwrap_struct(self: Self) -> Struct` - Unwraps this value to the `GlobalDeclaration::Struct` variant.
- `fn unwrap_function(self: Self) -> Function` - Unwraps this value to the `GlobalDeclaration::Function` variant.
- `fn unwrap_const_assert(self: Self) -> ConstAssert` - Unwraps this value to the `GlobalDeclaration::ConstAssert` variant.
- `fn unwrap_compound(self: Self) -> CompoundGlobalDeclaration` - Unwraps this value to the `GlobalDeclaration::Compound` variant.
- `fn is_void(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_declaration(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_type_alias(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_struct(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_function(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_const_assert(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_compound(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn remove_voids(self: & mut Self)` - Remove all [`Statement::Void`].
- `fn visibility(self: &Self) -> Visibility` - Get the [`Visibility`] of a global declaration.

**Trait Implementations:**

- **From**
  - `fn from(value: ConstAssert) -> Self`
- **From**
  - `fn from(value: Declaration) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: Function) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SyntaxNode**
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(value: Struct) -> Self`
- **FromStr**
  - `fn from_str(source: &str) -> Result<Self, <Self as >::Err>`
- **From**
  - `fn from(value: CompoundGlobalDeclaration) -> Self`
- **From**
  - `fn from(value: TypeAlias) -> Self`



## wgsl_parse::syntax::GlobalDeclarationNode

*Type Alias*: `Spanned<GlobalDeclaration>`



## wgsl_parse::syntax::GlobalDirective

*Enum*

**Variants:**
- `Diagnostic(DiagnosticDirective)`
- `Enable(EnableDirective)`
- `Requires(RequiresDirective)`

**Methods:**

- `fn is_diagnostic(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_enable(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_requires(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn unwrap_diagnostic(self: Self) -> DiagnosticDirective` - Unwraps this value to the `GlobalDirective::Diagnostic` variant.
- `fn unwrap_enable(self: Self) -> EnableDirective` - Unwraps this value to the `GlobalDirective::Enable` variant.
- `fn unwrap_requires(self: Self) -> RequiresDirective` - Unwraps this value to the `GlobalDirective::Requires` variant.

**Trait Implementations:**

- **FromStr**
  - `fn from_str(source: &str) -> Result<Self, <Self as >::Err>`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **From**
  - `fn from(value: EnableDirective) -> Self`
- **From**
  - `fn from(value: DiagnosticDirective) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: RequiresDirective) -> Self`



## wgsl_parse::syntax::Ident

*Struct*

Identifiers correspond to WGSL `ident` syntax node, except that they have several
convenience features:
* Can be shared by cloning (they are shared pointers)
* Can be [renamed][Self::rename] (with interior mutability)
* References to the same Ident can be [counted][Self::use_count]
* Equality and Hash compares the reference, NOT the internal string value

**Tuple Struct**: `()`

**Methods:**

- `fn new(name: String) -> Ident` - Create a new Ident
- `fn name(self: &Self) -> RwLockReadGuard<String>` - Get the name of the Ident
- `fn rename(self: & mut Self, name: String)` - Rename all shared instances of the ident
- `fn use_count(self: &Self) -> usize` - Count shared instances of the ident

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(name: String) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::IfClause

*Struct*

**Fields:**
- `expression: ExpressionNode`
- `body: CompoundStatement`

**Traits:** SyntaxNode

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::IfStatement

*Struct*

**Fields:**
- `attributes: Attributes`
- `if_clause: IfClause`
- `else_if_clauses: Vec<ElseIfClause>`
- `else_clause: Option<ElseClause>`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::Import

*Struct*

WESL imports extension

**Fields:**
- `path: Vec<String>`
- `content: ImportContent`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## wgsl_parse::syntax::ImportContent

*Enum*

WESL imports extension

**Variants:**
- `Item(ImportItem)`
- `Collection(Vec<Import>)`

**Methods:**

- `fn is_item(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_collection(self: &Self) -> bool` - Returns `true` if this value is of type `

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_parse::syntax::ImportItem

*Struct*

WESL imports extension

**Fields:**
- `ident: Ident`
- `rename: Option<Ident>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::ImportStatement

*Struct*

WESL imports extension

**Fields:**
- `attributes: Attributes`
- `visibility: Visibility`
- `path: Option<ModulePath>`
- `content: ImportContent`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **FromStr**
  - `fn from_str(source: &str) -> Result<Self, <Self as >::Err>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_parse::syntax::IncrementStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `expression: ExpressionNode`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::IndexingExpression

*Struct*

**Fields:**
- `base: ExpressionNode`
- `index: ExpressionNode`

**Traits:** SyntaxNode

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgsl_parse::syntax::InterpolateAttribute

*Struct*

**Fields:**
- `ty: InterpolationType`
- `sampling: Option<InterpolationSampling>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_parse::syntax::LiteralExpression

*Enum*

**Variants:**
- `Bool(bool)`
- `AbstractInt(i64)`
- `AbstractFloat(f64)`
- `I32(i32)`
- `U32(u32)`
- `F32(f32)`
- `F16(f32)`
- `I64(i64)` - naga extension
- `U64(u64)` - naga extension
- `F64(f64)` - naga extension

**Methods:**

- `fn is_bool(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_abstract_int(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_abstract_float(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_i_32(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_u_32(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_f_32(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_f_16(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_i_64(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_u_64(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_f_64(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn unwrap_bool(self: Self) -> bool` - Unwraps this value to the `LiteralExpression::Bool` variant.
- `fn unwrap_abstract_int(self: Self) -> i64` - Unwraps this value to the `LiteralExpression::AbstractInt` variant.
- `fn unwrap_abstract_float(self: Self) -> f64` - Unwraps this value to the `LiteralExpression::AbstractFloat` variant.
- `fn unwrap_i_32(self: Self) -> i32` - Unwraps this value to the `LiteralExpression::I32` variant.
- `fn unwrap_u_32(self: Self) -> u32` - Unwraps this value to the `LiteralExpression::U32` variant.
- `fn unwrap_f_32(self: Self) -> f32` - Unwraps this value to the `LiteralExpression::F32` variant.
- `fn unwrap_f_16(self: Self) -> f32` - Unwraps this value to the `LiteralExpression::F16` variant.
- `fn unwrap_i_64(self: Self) -> i64` - Unwraps this value to the `LiteralExpression::I64` variant.
- `fn unwrap_u_64(self: Self) -> u64` - Unwraps this value to the `LiteralExpression::U64` variant.
- `fn unwrap_f_64(self: Self) -> f64` - Unwraps this value to the `LiteralExpression::F64` variant.

**Traits:** Copy, SyntaxNode

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(source: &str) -> Result<Self, <Self as >::Err>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(value: f64) -> Self`
- **From**
  - `fn from(value: f32) -> Self`
- **From**
  - `fn from(value: i64) -> Self`
- **From**
  - `fn from(value: u32) -> Self`
- **From**
  - `fn from(value: bool) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: i32) -> Self`



## wgsl_parse::syntax::LoopStatement

*Struct*

**Fields:**
- `attributes: Attributes`
- `body: CompoundStatement`
- `continuing: Option<ContinuingStatement>` - a ContinuingStatement can only appear inside a LoopStatement body, therefore it is

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::ModulePath

*Struct*

WESL imports extension

**Fields:**
- `origin: PathOrigin`
- `components: Vec<String>`

**Methods:**

- `fn new(origin: PathOrigin, components: Vec<String>) -> Self` - Create a new module path from components.
- `fn new_root() -> Self` - Create a module path that refers to the root module, i.e. `package`.
- `fn from_path<impl AsRef<std::path::Path>>(path: impl Trait) -> Self` - Create a new module path from a filesystem path.
- `fn to_path_buf(self: &Self) -> std::path::PathBuf` - Create a `PathBuf` from a `ModulePath`.
- `fn push(self: & mut Self, item: &str)` - Append a component to the path.
- `fn first(self: &Self) -> Option<&str>` - Get the first component of the module path.
- `fn last(self: &Self) -> Option<&str>` - Get the last component of the module path.
- `fn join<impl IntoIterator<Item = String>>(self: Self, suffix: impl Trait) -> Self` - Append `suffix` to the module path.
- `fn join_path(self: &Self, suffix: &Self) -> Self` - Append `suffix` to the module path.
- `fn starts_with(self: &Self, prefix: &Self) -> bool` - Whether the module path starts with a `prefix`.
- `fn is_root(self: &Self) -> bool` - Whether the module path points at the route module.

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>` - Parse a WGSL string into a module path.



## wgsl_parse::syntax::NamedComponentExpression

*Struct*

**Fields:**
- `base: ExpressionNode`
- `component: Ident`

**Traits:** SyntaxNode

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::ParenthesizedExpression

*Struct*

**Fields:**
- `expression: ExpressionNode`

**Traits:** SyntaxNode

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::PathOrigin

*Enum*

WESL imports extension

**Variants:**
- `Absolute` - Import relative to the current package root, starting with 'package::'.
- `Relative(usize)` - Import relative to the current module, starting with 'super::'. The usize is the number of 'super's.
- `Package(String)` - Import from a package dependency, starting with the extern package name.

**Methods:**

- `fn is_absolute(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_relative(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_package(self: &Self) -> bool` - Returns `true` if this value is of type `

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::RequiresDirective

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `extensions: Vec<String>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgsl_parse::syntax::ReturnStatement

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `expression: Option<ExpressionNode>`

**Trait Implementations:**

- **From**
  - `fn from(expression: Expression) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(expression: ExpressionNode) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::Statement

*Enum*

**Variants:**
- `Void`
- `Compound(CompoundStatement)`
- `Assignment(AssignmentStatement)`
- `Increment(IncrementStatement)`
- `Decrement(DecrementStatement)`
- `If(IfStatement)`
- `Switch(SwitchStatement)`
- `Loop(LoopStatement)`
- `For(ForStatement)`
- `While(WhileStatement)`
- `Break(BreakStatement)`
- `Continue(ContinueStatement)`
- `Return(ReturnStatement)`
- `Discard(DiscardStatement)`
- `FunctionCall(FunctionCallStatement)`
- `ConstAssert(ConstAssertStatement)`
- `Declaration(DeclarationStatement)`

**Methods:**

- `fn unwrap_void(self: Self)` - Unwraps this value to the `Statement::Void` variant.
- `fn unwrap_compound(self: Self) -> CompoundStatement` - Unwraps this value to the `Statement::Compound` variant.
- `fn unwrap_assignment(self: Self) -> AssignmentStatement` - Unwraps this value to the `Statement::Assignment` variant.
- `fn unwrap_increment(self: Self) -> IncrementStatement` - Unwraps this value to the `Statement::Increment` variant.
- `fn unwrap_decrement(self: Self) -> DecrementStatement` - Unwraps this value to the `Statement::Decrement` variant.
- `fn unwrap_if(self: Self) -> IfStatement` - Unwraps this value to the `Statement::If` variant.
- `fn unwrap_switch(self: Self) -> SwitchStatement` - Unwraps this value to the `Statement::Switch` variant.
- `fn unwrap_loop(self: Self) -> LoopStatement` - Unwraps this value to the `Statement::Loop` variant.
- `fn unwrap_for(self: Self) -> ForStatement` - Unwraps this value to the `Statement::For` variant.
- `fn unwrap_while(self: Self) -> WhileStatement` - Unwraps this value to the `Statement::While` variant.
- `fn unwrap_break(self: Self) -> BreakStatement` - Unwraps this value to the `Statement::Break` variant.
- `fn unwrap_continue(self: Self) -> ContinueStatement` - Unwraps this value to the `Statement::Continue` variant.
- `fn unwrap_return(self: Self) -> ReturnStatement` - Unwraps this value to the `Statement::Return` variant.
- `fn unwrap_discard(self: Self) -> DiscardStatement` - Unwraps this value to the `Statement::Discard` variant.
- `fn unwrap_function_call(self: Self) -> FunctionCallStatement` - Unwraps this value to the `Statement::FunctionCall` variant.
- `fn unwrap_const_assert(self: Self) -> ConstAssertStatement` - Unwraps this value to the `Statement::ConstAssert` variant.
- `fn unwrap_declaration(self: Self) -> DeclarationStatement` - Unwraps this value to the `Statement::Declaration` variant.
- `fn is_void(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_compound(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_assignment(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_increment(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_decrement(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_if(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_switch(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_loop(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_for(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_while(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_break(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_continue(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_return(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_discard(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_function_call(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_const_assert(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_declaration(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn remove_voids(self: & mut Self)` - Remove all [`Statement::Void`]

**Trait Implementations:**

- **From**
  - `fn from(value: ForStatement) -> Self`
- **From**
  - `fn from(value: DecrementStatement) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(value: ContinueStatement) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: LoopStatement) -> Self`
- **From**
  - `fn from(value: IncrementStatement) -> Self`
- **From**
  - `fn from(value: FunctionCallStatement) -> Self`
- **From**
  - `fn from(value: BreakStatement) -> Self`
- **FromStr**
  - `fn from_str(source: &str) -> Result<Self, <Self as >::Err>`
- **From**
  - `fn from(value: SwitchStatement) -> Self`
- **From**
  - `fn from(value: AssignmentStatement) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **From**
  - `fn from(value: DiscardStatement) -> Self`
- **From**
  - `fn from(value: WhileStatement) -> Self`
- **From**
  - `fn from(value: IfStatement) -> Self`
- **From**
  - `fn from(value: DeclarationStatement) -> Self`
- **From**
  - `fn from(value: CompoundStatement) -> Self`
- **From**
  - `fn from(value: ReturnStatement) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: ConstAssertStatement) -> Self`



## wgsl_parse::syntax::StatementNode

*Type Alias*: `Spanned<Statement>`



## wgsl_parse::syntax::Struct

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `visibility: Visibility`
- `ident: Ident`
- `members: Vec<StructMemberNode>`

**Methods:**

- `fn new(ident: Ident) -> Self`

**Trait Implementations:**

- **SyntaxNode**
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::StructMember

*Struct*

**Fields:**
- `attributes: Attributes`
- `ident: Ident`
- `ty: TypeExpression`

**Methods:**

- `fn new(ident: Ident, ty: TypeExpression) -> Self`

**Trait Implementations:**

- **SyntaxNode**
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::StructMemberNode

*Type Alias*: `Spanned<StructMember>`



## wgsl_parse::syntax::SwitchClause

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `case_selectors: Vec<CaseSelector>`
- `body: CompoundStatement`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`



## wgsl_parse::syntax::SwitchStatement

*Struct*

**Fields:**
- `attributes: Attributes`
- `expression: ExpressionNode`
- `body_attributes: Attributes`
- `clauses: Vec<SwitchClause>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::TemplateArg

*Struct*

**Fields:**
- `expression: ExpressionNode`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::TemplateArgs

*Type Alias*: `Option<Vec<TemplateArg>>`



## wgsl_parse::syntax::TranslationUnit

*Struct*

**Fields:**
- `imports: Vec<ImportStatement>`
- `global_directives: Vec<GlobalDirective>`
- `global_declarations: Vec<GlobalDeclarationNode>`

**Methods:**

- `fn new() -> Self` - New empty [`TranslationUnit`]
- `fn remove_voids(self: & mut Self)` - Remove all [`GlobalDeclaration::Void`] and [`Statement::Void`]
- `fn sort_declarations(self: & mut Self)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **FromStr**
  - `fn from_str(source: &str) -> Result<Self, <Self as >::Err>`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::TypeAlias

*Struct*

**Fields:**
- `attributes: Attributes` - WESL extension
- `visibility: Visibility`
- `ident: Ident`
- `ty: TypeExpression`

**Methods:**

- `fn new(ident: Ident, ty: TypeExpression) -> Self`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn ident(self: &Self) -> Option<Ident>`
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::TypeConstraint

*Struct*

**Fields:**
- `ident: Ident`
- `variants: Vec<TypeExpression>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: (Ident, Vec<TypeExpression>)) -> Self`



## wgsl_parse::syntax::TypeExpression

*Struct*

**Fields:**
- `path: Option<ModulePath>` - WESL extension
- `ident: Ident`
- `template_args: TemplateArgs`

**Methods:**

- `fn new(ident: Ident) -> Self` - New [`TypeExpression`] with no template.

**Traits:** SyntaxNode

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(ident: Ident) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## wgsl_parse::syntax::UnaryExpression

*Struct*

**Fields:**
- `operator: UnaryOperator`
- `operand: ExpressionNode`

**Traits:** SyntaxNode

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgsl_parse::syntax::Visibility

*Enum*

WESL visibility extension

**Variants:**
- `Private`
- `Package`
- `Public`

**Methods:**

- `fn is_private(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_package(self: &Self) -> bool` - Returns `true` if this value is of type `
- `fn is_public(self: &Self) -> bool` - Returns `true` if this value is of type `

**Traits:** Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> std::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgsl_parse::syntax::WhileStatement

*Struct*

**Fields:**
- `attributes: Attributes`
- `condition: ExpressionNode`
- `body: CompoundStatement`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SyntaxNode**
  - `fn attributes(self: &Self) -> &[AttributeNode]`
  - `fn attributes_mut(self: & mut Self) -> & mut [AttributeNode]`
  - `fn retain_attributes_mut<F>(self: & mut Self, f: F)`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgsl_parse::syntax::WorkgroupSizeAttribute

*Struct*

**Fields:**
- `x: ExpressionNode`
- `y: Option<ExpressionNode>`
- `z: Option<ExpressionNode>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



