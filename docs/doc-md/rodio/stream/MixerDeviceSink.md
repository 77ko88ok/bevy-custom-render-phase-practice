**rodio > stream > MixerDeviceSink**

# Module: stream::MixerDeviceSink

## Contents

**Functions**

- [`log_on_drop`](#log_on_drop) - When [`MixerDeviceSink`] is dropped a message is logged to stderr or
- [`mixer`](#mixer) - Access the sink's mixer.

---

## rodio::stream::MixerDeviceSink::log_on_drop

*Function*

When [`MixerDeviceSink`] is dropped a message is logged to stderr or
emitted through tracing if the tracing feature is enabled.

```rust
fn log_on_drop(self: & mut Self, enabled: bool)
```



## rodio::stream::MixerDeviceSink::mixer

*Function*

Access the sink's mixer.

```rust
fn mixer(self: &Self) -> &Mixer
```



