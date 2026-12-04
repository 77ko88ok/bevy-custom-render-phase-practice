**naga > front**

# Module: front

## Contents

**Modules**

- [`wgsl`](#wgsl) - Frontend for [WGSL][wgsl] (WebGPU Shading Language).

**Structs**

- [`SymbolTable`](#symboltable) - Structure responsible for managing variable lookups and keeping track of
- [`Typifier`](#typifier) - A table of types for an `Arena<Expression>`.

---

## naga::front::SymbolTable

*Struct*

Structure responsible for managing variable lookups and keeping track of
lexical scopes

The symbol table is generic over the variable representation and its name
to allow larger flexibility on the frontends on how they might represent them.

```
use naga::front::SymbolTable;

// Create a new symbol table with `u32`s representing the variable
let mut symbol_table: SymbolTable<&str, u32> = SymbolTable::default();

// Add two variables named `var1` and `var2` with 0 and 2 respectively
symbol_table.add("var1", 0);
symbol_table.add("var2", 2);

// Check that `var1` exists and is `0`
assert_eq!(symbol_table.lookup("var1"), Some(&0));

// Push a new scope and add a variable to it named `var1` shadowing the
// variable of our previous scope
symbol_table.push_scope();
symbol_table.add("var1", 1);

// Check that `var1` now points to the new value of `1` and `var2` still
// exists with its value of `2`
assert_eq!(symbol_table.lookup("var1"), Some(&1));
assert_eq!(symbol_table.lookup("var2"), Some(&2));

// Pop the scope
symbol_table.pop_scope();

// Check that `var1` now refers to our initial variable with value `0`
assert_eq!(symbol_table.lookup("var1"), Some(&0));
```

Scopes are ordered as a LIFO stack so a variable defined in a later scope
with the same name as another variable defined in a earlier scope will take
precedence in the lookup. Scopes can be added with [`push_scope`] and
removed with [`pop_scope`].

A root scope is added when the symbol table is created and must always be
present. Trying to pop it will result in a panic.

Variables can be added with [`add`] and looked up with [`lookup`]. Adding a
variable will do so in the currently active scope and as mentioned
previously a lookup will search from the current scope to the root scope.

[`push_scope`]: Self::push_scope
[`pop_scope`]: Self::push_scope
[`add`]: Self::add
[`lookup`]: Self::lookup

**Generic Parameters:**
- Name
- Var

**Methods:**

- `fn lookup<Q>(self: &Self, name: &Q) -> Option<&Var>` - Perform a lookup for a variable named `name`.
- `fn add(self: & mut Self, name: Name, var: Var) -> Option<Var>` - Adds a new variable to the current scope.
- `fn add_root(self: & mut Self, name: Name, var: Var) -> Option<Var>` - Adds a new variable to the root scope.
- `fn push_scope(self: & mut Self)` - Adds a new lexical scope.
- `fn pop_scope(self: & mut Self)` - Removes the current lexical scope and all its variables
- `fn reduce_lookup_scope(self: & mut Self)` - Reduces the lookup scope by one level.
- `fn reset_lookup_scope(self: & mut Self)` - Resets the lookup scope to the current scope.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self` - Constructs a new symbol table with a root scope



## naga::front::Typifier

*Struct*

A table of types for an `Arena<Expression>`.

A front end can use a `Typifier` to get types for an arena's expressions
while it is still contributing expressions to it. At any point, you can call
[`typifier.grow(expr, arena, ctx)`], where `expr` is a `Handle<Expression>`
referring to something in `arena`, and the `Typifier` will resolve the types
of all the expressions up to and including `expr`. Then you can write
`typifier[handle]` to get the type of any handle at or before `expr`.

Note that `Typifier` does *not* build an `Arena<Type>` as a part of its
usual operation. Ideally, a module's type arena should only contain types
actually needed by `Handle<Type>`s elsewhere in the module — functions,
variables, [`Compose`] expressions, other types, and so on — so we don't
want every little thing that occurs as the type of some intermediate
expression to show up there.

Instead, `Typifier` accumulates a [`TypeResolution`] for each expression,
which refers to the `Arena<Type>` in the [`ResolveContext`] passed to `grow`
as needed. [`TypeResolution`] is a lightweight representation for
intermediate types like this; see its documentation for details.

If you do need to register a `Typifier`'s conclusion in an `Arena<Type>`
(say, for a [`LocalVariable`] whose type you've inferred), you can use
[`register_type`] to do so.

[`typifier.grow(expr, arena)`]: Typifier::grow
[`register_type`]: Typifier::register_type
[`Compose`]: crate::Expression::Compose
[`LocalVariable`]: crate::LocalVariable

**Methods:**

- `fn new() -> Self`
- `fn reset(self: & mut Self)`
- `fn get<'a>(self: &'a Self, expr_handle: Handle<crate::Expression>, types: &'a UniqueArena<crate::Type>) -> &'a crate::TypeInner`
- `fn register_type(self: &Self, expr_handle: Handle<crate::Expression>, types: & mut UniqueArena<crate::Type>) -> Handle<crate::Type>` - Add an expression's type to an `Arena<Type>`.
- `fn grow(self: & mut Self, expr_handle: Handle<crate::Expression>, expressions: &Arena<crate::Expression>, ctx: &ResolveContext) -> Result<(), ResolveError>` - Grow this typifier until it contains a type for `expr_handle`.
- `fn invalidate(self: & mut Self, expr_handle: Handle<crate::Expression>, expressions: &Arena<crate::Expression>, ctx: &ResolveContext) -> Result<(), ResolveError>` - Recompute the type resolution for `expr_handle`.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Index**
  - `fn index(self: &Self, handle: Handle<crate::Expression>) -> &<Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: wgsl

Frontend for [WGSL][wgsl] (WebGPU Shading Language).

[wgsl]: https://gpuweb.github.io/gpuweb/wgsl.html



