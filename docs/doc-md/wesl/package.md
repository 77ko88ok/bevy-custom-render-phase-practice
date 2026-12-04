**wesl > package**

# Module: package

## Contents

**Structs**

- [`Package`](#package) - The type holding the source code of packages.
- [`PackageBuilder`](#packagebuilder) - A builder that generates code for WESL packages.
- [`PackageModule`](#packagemodule) - The type holding the source code of individual modules in packages.

**Enums**

- [`ScanDirectoryError`](#scandirectoryerror) - Error type for [`PackageBuilder::scan_root`].

---

## wesl::package::Package

*Struct*

The type holding the source code of packages.

This struct is produced by [`PackageBuilder::scan_root`], but one can also create or edit
packages manually by modifying this struct. The final package is produced by calling
[`Self::build_artifact`] or [`Self::codegen`].

**Fields:**
- `crate_name: String`
- `root: PackageModule`
- `dependencies: Vec<&'static StaticPackage>`

**Methods:**

- `fn validate(self: Self) -> Result<Self, Error>` - Run [validation][pass::validate_wesl] on each of the scanned files.



## wesl::package::PackageBuilder

*Struct*

A builder that generates code for WESL packages.

WESL packages are bundles of shader files that can be reused in other projects, like
Rust crates. See the `consumer` example to see how to use them.

This type is mainly designed to be used in a build script (`build.rs` file). Add `wesl`
to the build-dependencies of your project and enable the `package` feature flag.

# Usage

```no_run
// in build.rs
# #[allow(clippy::needless_doctest_main)]
fn main() {
#  #[cfg(feature = "package")]
   wesl::package::PackageBuilder::new("my_package")
       // read all wesl files in the directory "src/shaders"
       .scan_root("src/shaders")
       .expect("failed to scan WESL files")
       // validation is optional
       .validate()
       .inspect_err(|e| eprintln!("{e}"))
       .expect("validation error")
       // write "my_package.rs" in OUT_DIR
       .build_artifact()
       .expect("failed to build artifact");
}
```

Then, in your `lib.rs` file, expose the generated module with the [`wesl_core::wesl_pkg`] macro.

```rust,ignore
wesl::wesl_pkg!(pub my_package);
```

The package name must be a valid rust identifier, E.g. it must not contain dashes `-`.
Dashes are replaced with underscores `_`.

**Methods:**

- `fn new(name: &str) -> Self`
- `fn add_package(self: Self, pkg: &'static StaticPackage) -> Self` - Add a package dependency.
- `fn add_packages<impl IntoIterator<Item = &'static StaticPackage>>(self: Self, pkgs: impl Trait) -> Self` - Add several package dependencies.
- `fn scan_root<impl AsRef<Path>>(self: Self, pkg_root_dir: impl Trait) -> Result<Package, ScanDirectoryError>` - Read all files to include in the package, starting from the package root directory.
- `fn scan_toml<impl AsRef<Path>>(self: Self, toml_path: impl Trait) -> Result<Package, TomlError>` - Reads a wesl.toml file and builds a package from its configuration.



## wesl::package::PackageModule

*Struct*

The type holding the source code of individual modules in packages.

See [`Package`].

**Fields:**
- `name: String`
- `source: String`
- `submodules: Vec<PackageModule>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wesl::package::ScanDirectoryError

*Enum*

Error type for [`PackageBuilder::scan_root`].

**Variants:**
- `RootNotFound(std::PathBuf)`
- `ReservedModName(String)`
- `Io(std::io::Error)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: std::io::Error) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`



