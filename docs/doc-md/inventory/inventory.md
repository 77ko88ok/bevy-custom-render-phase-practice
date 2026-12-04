**inventory**

# Module: inventory

## Contents

**Macros**

- [`collect`](#collect) - Associate a plugin registry with the specified type.
- [`submit`](#submit) - Enter an element into the plugin registry corresponding to its type.

**Traits**

- [`Collect`](#collect) - Trait bound corresponding to types that can be iterated by inventory::iter.

**Type Aliases**

- [`iter`](#iter) - An iterator over plugins registered of a given type.

---

## inventory::Collect

*Trait*

Trait bound corresponding to types that can be iterated by inventory::iter.

This trait cannot be implemented manually. Instead use the [`collect`] macro
which expands to an implementation of this trait for the given type.

# Examples

```
use inventory::Collect;

fn count_plugins<T: Collect>() -> usize {
    inventory::iter::<T>.into_iter().count()
}
```



## inventory::collect

*Declarative Macro*

Associate a plugin registry with the specified type.

This call must be in the same crate that defines the plugin type. This macro
does not "run" anything so place it outside of any function body.

# Examples

Suppose we are writing a command line flags library and want to allow any
source file in the application to register command line flags that are
relevant to it.

This is the flag registration style used by [gflags] and is better suited
for large scale development than maintaining a single central list of flags,
as the central list would become an endless source of merge conflicts.

[gflags]: https://gflags.github.io/gflags/

```
pub struct Flag {
    short: char,
    name: &'static str,
    /* ... */
}

inventory::collect!(Flag);
```

Refer to the [crate level documentation](index.html) for a complete example
of submitting plugins and iterating a plugin registry.

```rust
macro_rules! collect {
    ($ty:ty) => { ... };
}
```



## inventory::iter

*Type Alias*: `private::iter<T>`

An iterator over plugins registered of a given type.

The value `inventory::iter::<T>` is an iterator with element type `&'static
T`.

There is no guarantee about the order that plugins of the same type are
visited by the iterator. They may be visited in any order.

# Examples

```
# struct Flag {
#     short: char,
#     name: &'static str,
# }
#
# inventory::collect!(Flag);
#
# const IGNORE: &str = stringify! {
use my_flags::Flag;
# };

fn main() {
    for flag in inventory::iter::<Flag> {
        println!("-{}, --{}", flag.short, flag.name);
    }
}
```

Refer to the [crate level documentation](index.html) for a complete example
of instantiating a plugin registry and submitting plugins.



## inventory::submit

*Declarative Macro*

Enter an element into the plugin registry corresponding to its type.

This call may be in the same crate that defines the type, or downstream in
any crate that depends on that crate.

This macro does not "run" anything so place it outside of any function body.
In particular, note that all `submit!` invocations across all source files
linked into your application all take effect simultaneously. A `submit!`
invocation is not a statement that needs to be called from `main` in order
to execute.

# Examples

Put `submit!` invocations outside of any function body.

```
# struct Flag;
#
# impl Flag {
#     const fn new(short: char, name: &'static str) -> Self {
#         Flag
#     }
# }
#
# inventory::collect!(Flag);
#
inventory::submit! {
    Flag::new('v', "verbose")
}
#
# fn main() {}
```

Do not try to invoke `submit!` from inside of a function body as it does not
do what you want.

```compile_fail
// Do not do this.
fn submit_flags(has_verbose_flag: bool) {
    if has_verbose_flag {
        inventory::submit! {
            Flag::new('v', "verbose")
        }
    }
}
```

Refer to the [crate level documentation](index.html) for a complete example
of instantiating and iterating a plugin registry.

```rust
macro_rules! submit {
    ($($value:tt)*) => { ... };
}
```



