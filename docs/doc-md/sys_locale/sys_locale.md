**sys_locale**

# Module: sys_locale

## Contents

**Functions**

- [`get_locale`](#get_locale) - Returns the most preferred locale for the system or application.
- [`get_locales`](#get_locales) - Returns the preferred locales for the system or application, in descending order of preference.

---

## sys_locale::get_locale

*Function*

Returns the most preferred locale for the system or application.

This is equivalent to `get_locales().next()` (the first entry).

# Returns

Returns [`Some(String)`] with a BCP 47 language tag inside.  
If the locale couldn't be obtained, [`None`] is returned instead.

# Example

```no_run
use sys_locale::get_locale;

let current_locale = get_locale().unwrap_or_else(|| String::from("en-US"));

println!("The locale is {}", current_locale);
```

```rust
fn get_locale() -> Option<alloc::string::String>
```



## sys_locale::get_locales

*Function*

Returns the preferred locales for the system or application, in descending order of preference.

# Returns

Returns an [`Iterator`] with any number of BCP 47 language tags inside.  
If no locale preferences could be obtained, the iterator will be empty.

# Example

```no_run
use sys_locale::get_locales;

let mut  locales = get_locales();

println!("The most preferred locale is {}", locales.next().unwrap_or("en-US".to_string()));
println!("The least preferred locale is {}", locales.last().unwrap_or("en-US".to_string()));
```

```rust
fn get_locales() -> impl Trait
```



