**const_panic > concat_panic_**

# Module: concat_panic_

## Contents

**Functions**

- [`concat_panic`](#concat_panic) - Panics by concatenating the argument slice.

**Constants**

- [`MAX_PANIC_MSG_LEN`](#max_panic_msg_len) - The maximum length of panic messages (in bytes),

---

## const_panic::concat_panic_::MAX_PANIC_MSG_LEN

*Constant*: `usize`

The maximum length of panic messages (in bytes),
after which the message is truncated.

# Value

The value of this constant is determined by these things, from higher to lower priority:
- the `CONST_PANIC_MAX_LENGTH` environment variable,
  in bytes and in base 10 (decimal).
  If the value of this env var is either an empty string or `_`,
  then it has the same effect as not defining it.
- the amount of bits of the target platform:
    - on 16 bit: 512 bytes
    - on any other bit count: 32768 bytes




## const_panic::concat_panic_::concat_panic

*Function*

Panics by concatenating the argument slice.

This is the function that the [`concat_panic`](macro@concat_panic) macro calls to panic.

# Example

Here's how to panic with formatting without using any macros:

```compile_fail
use const_panic::{FmtArg, PanicVal, concat_panic};

const _: () = concat_panic(&[&[
    PanicVal::write_str("\nthe error was "),
    PanicVal::from_u8(100, FmtArg::DISPLAY),
    PanicVal::write_str(" and "),
    PanicVal::from_str("\nHello\tworld", FmtArg::DEBUG),
]]);


```
That fails to compile with this error message:
```text
error[E0080]: evaluation of constant value failed
  --> src/concat_panic_.rs:13:15
   |
6  |   const _: () = concat_panic(&[&[
   |  _______________^
7  | |     PanicVal::write_str("\nthe error was "),
8  | |     PanicVal::from_u8(100, FmtArg::DISPLAY),
9  | |     PanicVal::write_str(" and "),
10 | |     PanicVal::from_str("\nHello\tworld", FmtArg::DEBUG),
11 | | ]]);
   | |___^ the evaluated program panicked at '
the error was 100 and "\nHello\tworld"', src/concat_panic_.rs:6:15
```


```rust
fn concat_panic(args: &[&[crate::PanicVal]]) -> never
```



