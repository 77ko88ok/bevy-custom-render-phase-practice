**naga > front > SymbolTable**

# Module: front::SymbolTable

## Contents

**Functions**

- [`add`](#add) - Adds a new variable to the current scope.
- [`lookup`](#lookup) - Perform a lookup for a variable named `name`.
- [`pop_scope`](#pop_scope) - Removes the current lexical scope and all its variables
- [`push_scope`](#push_scope) - Adds a new lexical scope.

---

## naga::front::SymbolTable::add

*Function*

Adds a new variable to the current scope.

Returns the previous variable with the same name in this scope if it
exists, so that the frontend might handle it in case variable shadowing
is disallowed.

```rust
fn add(self: & mut Self, name: Name, var: Var) -> Option<Var>
```



## naga::front::SymbolTable::lookup

*Function*

Perform a lookup for a variable named `name`.

As stated in the struct level documentation the lookup will proceed from
the current scope to the root scope, returning `Some` when a variable is
found or `None` if there doesn't exist a variable with `name` in any
scope.

```rust
fn lookup<Q>(self: &Self, name: &Q) -> Option<&Var>
```



## naga::front::SymbolTable::pop_scope

*Function*

Removes the current lexical scope and all its variables

# PANICS
- If the current lexical scope is the root scope
- If the current lookup scope doesn't match the current scope

```rust
fn pop_scope(self: & mut Self)
```



## naga::front::SymbolTable::push_scope

*Function*

Adds a new lexical scope.

All variables declared after this point will be added to this scope
until another scope is pushed or [`pop_scope`] is called, causing this
scope to be removed along with all variables added to it.

# PANICS
- If the current lookup scope doesn't match the current scope

[`pop_scope`]: Self::pop_scope

```rust
fn push_scope(self: & mut Self)
```



