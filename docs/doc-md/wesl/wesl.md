**wesl**

# Module: wesl

## Contents

**Modules**

- [`error`](#error) - [`enum@Error`] types.
- [`mangler`](#mangler) - [`Mangler`] trait and implementations.
- [`package`](#package) - Shader packaging.
- [`pass`](#pass) - Low-level reusable compilation passes.
- [`resolver`](#resolver) - [`Resolver`] trait and implementations.
- [`sourcemap`](#sourcemap) - [`SourceMap`] trait and implementations.
- [`toml_cfg`](#toml_cfg) - `wesl.toml` configuration parsing and file scanning.

---

## Module: error

[`enum@Error`] types.



## Module: mangler

[`Mangler`] trait and implementations.



## Module: package

Shader packaging.



## Module: pass

Low-level reusable compilation passes.



## Module: resolver

[`Resolver`] trait and implementations.



## Module: sourcemap

[`SourceMap`] trait and implementations.



## Module: toml_cfg

`wesl.toml` configuration parsing and file scanning.

This module handles reading wesl.toml configuration files and building
module hierarchies from glob patterns.

```toml
# Version of WESL used in this project.
edition = "2026_pre"

# Optional, can be auto-inferred from the existence of a package manager file.
# Inclusion of this field is encouraged.
package-manager = "npm"

# Where are the shaders located. This is the path of `package::`.
root = "./shaders"

# Optional
include = [ "shaders/**/*.wesl", "shaders/**/*.wgsl" ]

# Optional.
# Some projects have large folders that we shouldn't react to.
exclude = [ "**/test" ]

# Lists all used dependencies
[dependencies]
# Shorthand for `foolib = { package = "foolib" }`
foolib = {}
# Can be used for renaming packages. Now bevy in my code is called "cute_bevy".
cute_bevy = { package = "bevy" }
# File path to a folder with a wesl.toml. Simplest kind of dependency.
mylib = { path = "../mylib" }
```




