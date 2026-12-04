**wesl > toml_cfg**

# Module: toml_cfg

## Contents

**Structs**

- [`PackageConfig`](#packageconfig) - Package configuration fields.
- [`ScanResult`](#scanresult) - Result of scanning files, including any non-fatal warnings.
- [`WeslToml`](#wesltoml) - Parsed wesl.toml configuration.

**Enums**

- [`DependenciesConfig`](#dependenciesconfig) - The `[dependencies]` section of wesl.toml.
- [`DependencySpec`](#dependencyspec) - A single dependency specification.
- [`DependencySpecProxy`](#dependencyspecproxy) - Intermediate data type for serialization / deserialization
- [`PackageManager`](#packagemanager)
- [`ScanWarning`](#scanwarning) - Warning emitted during file scanning (non-fatal).
- [`WeslEdition`](#wesledition)

**Functions**

- [`scan_from_config`](#scan_from_config) - Scan files based on a WeslToml and build a Module hierarchy.

---

## wesl::toml_cfg::DependenciesConfig

*Enum*

The `[dependencies]` section of wesl.toml.

**Variants:**
- `None` - No dependencies specified.
- `Auto` - Automatic dependency detection: `dependencies = "auto"`
- `Manual(std::HashMap<String, DependencySpec>)` - Explicit dependency table.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`



## wesl::toml_cfg::DependencySpec

*Enum*

A single dependency specification.

**Variants:**
- `Auto` - Auto: `mydep = { }`
- `Package(String)` - Package name (for renaming): `mydep = { package = "actual_name" }`
- `Path(String)` - Local path: `mydep = { path = "../lib" }`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **From**
  - `fn from(cfg: DependencySpecProxy) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wesl::toml_cfg::DependencySpecProxy

*Enum*

Intermediate data type for serialization / deserialization

**Variants:**
- `Package{ package: String }`
- `Path{ path: String }`
- `Auto{  }`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(dep: DependencySpec) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## wesl::toml_cfg::PackageConfig

*Struct*

Package configuration fields.

**Fields:**
- `edition: WeslEdition` - WESL edition (required).
- `package_manager: PackageManager` - Package manager: "npm" or "cargo". Auto-detected if not specified.
- `root: std::PathBuf` - Package root directory for package:: syntax. Default: "./shaders/"
- `include: Vec<String>` - Glob patterns for files to include. Default: all .wesl/.wgsl in root.
- `exclude: Vec<String>` - Glob patterns for files to exclude. Default: empty.

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wesl::toml_cfg::PackageManager

*Enum*

**Variants:**
- `Cargo`
- `Npm`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::toml_cfg::ScanResult

*Struct*

Result of scanning files, including any non-fatal warnings.

**Fields:**
- `module: crate::PackageModule` - The package root module containing the scanned file hierarchy.
- `warnings: Vec<ScanWarning>` - Warnings encountered during scanning.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::toml_cfg::ScanWarning

*Enum*

Warning emitted during file scanning (non-fatal).

**Variants:**
- `InvalidIdentifier{ component: String, file: std::PathBuf }` - A path component is not a valid WGSL identifier; file was skipped.
- `ReservedModName{ name: String, file: std::PathBuf }` - A path component is a reserved module name; file was skipped.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::toml_cfg::WeslEdition

*Enum*

**Variants:**
- `Unstable2026`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wesl::toml_cfg::WeslToml

*Struct*

Parsed wesl.toml configuration.

**Fields:**
- `package: PackageConfig` - Package configuration.
- `dependencies: DependenciesConfig` - The `[dependencies]` section.

**Methods:**

- `fn from_file<impl AsRef<Path>>(path: impl Trait) -> Result<Self, TomlError>` - Parse a wesl.toml file from a path.
- `fn parse_str(content: &str) -> Result<Self, TomlError>` - Parse a wesl.toml from string content.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wesl::toml_cfg::scan_from_config

*Function*

Scan files based on a WeslToml and build a Module hierarchy.

This is the main entry point called by `PackageBuilder::scan_toml`.

```rust
fn scan_from_config(pkg_name: &str, toml_dir: &std::Path, config: &WeslToml) -> Result<ScanResult, crate::error::TomlError>
```



