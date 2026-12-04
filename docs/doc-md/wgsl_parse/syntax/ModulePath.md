**wgsl_parse > syntax > ModulePath**

# Module: syntax::ModulePath

## Contents

**Functions**

- [`new_root`](#new_root) - Create a module path that refers to the root module, i.e. `package`.

---

## wgsl_parse::syntax::ModulePath::new_root

*Function*

Create a module path that refers to the root module, i.e. `package`.

Technically `import package;` is not a valid import statement in WESL code.
However adding an item to the path, such as `import package::foo;` points at
declaration `foo` in the root module.

```rust
fn new_root() -> Self
```



