<p align="center">
  <a href="https://mytracelight.my.id/?utm_source=github&utm_medium=logo" target="_blank">
    <b>MyTraceLight</b>
  </a>
</p>

# MyTraceLight Rust SDK: mytracelight

This crate provides support for logging events and errors / panics to the
[MyTraceLight] error logging service. It integrates with the standard panic
system in Rust as well as a few popular error handling setups.

[MyTraceLight]: https://mytracelight.my.id/

## Quickstart

The most convenient way to use this library is via the [`mytracelight::init`] function,
which starts a mytracelight client with a default set of integrations, and binds
it to the current [`Hub`]. More Information on how to use MyTraceLight in parallel,
concurrent and async scenarios can be found on the [`Hub`] docs as well.

The [`mytracelight::init`] function returns a guard that when dropped will flush Events that were not
yet sent to the mytracelight service. It has a two second deadline for this so shutdown of
applications might slightly delay as a result of this. Keep the guard around or sending events
will not work.

```rust
let _guard = mytracelight::init("https://key@mytracelight.my.id/42");
mytracelight::capture_message("Hello World!", mytracelight::Level::Info);
// when the guard goes out of scope here, the client will wait up to two
// seconds to send remaining events to the service.
```

More complex examples on how to use mytracelight can also be found in [examples]. Extended instructions
may also be found on [MyTraceLight itself].

[`mytracelight::init`]: https://docs.rs/mytracelight/0.49.6/mytracelight/fn.init.html
[`Hub`]: https://docs.rs/mytracelight/0.49.6/mytracelight/struct.Hub.html
[examples]: https://github.com/Endless-Creative-Corp/mytracelight-rust/tree/main/mytracelight/examples
[MyTraceLight itself]: https://app.mytracelight.my.id/docs/platforms/rust

## Integrations

What makes this crate useful are its various integrations. Some of them are enabled by
default; See [Features]. Uncommon integrations or integrations for deprecated parts of
the ecosystem require a feature flag. For available integrations and how to use them, see
[integrations] and [apply_defaults].

[Features]: #features
[integrations]: https://docs.rs/mytracelight/0.49.6/mytracelight/integrations/index.html
[apply_defaults]: https://docs.rs/mytracelight/0.49.6/mytracelight/fn.apply_defaults.html

## Minimal API

This crate comes fully-featured. If the goal is to instrument libraries for usage
with mytracelight, or to extend mytracelight with a custom [`Integration`] or a [`Transport`],
one should use the [`mytracelight-core`] crate instead.

[`Integration`]: https://docs.rs/mytracelight/0.49.6/mytracelight/trait.Integration.html
[`Transport`]: https://docs.rs/mytracelight/0.49.6/mytracelight/trait.Transport.html
[`mytracelight-core`]: https://crates.io/crates/mytracelight-core


## Features

Additional functionality and integrations are enabled via feature flags. Some features require
extra setup to function properly.

| Feature           | Default | Is Integration | Deprecated | Additional notes                                                                         |
| --------------    | ------- | -------------- | ---------- | ---------------------------------------------------------------------------------------- |
| `backtrace`       | ✅      | 🔌             |            |                                                                                          |
| `contexts`        | ✅      | 🔌             |            |                                                                                          |
| `panic`           | ✅      | 🔌             |            |                                                                                          |
| `transport`       | ✅      |                |            |                                                                                          |
| `anyhow`          |         | 🔌             |            |                                                                                          |
| `test`            |         |                |            |                                                                                          |
| `logs`            | ✅      |                |            | Enables structured log capture APIs.                                                     |
| `metrics`         | ✅      |                |            | Enables metrics capture APIs.                                                            |
| `debug-images`    | ✅      | 🔌             |            |                                                                                          |
| `log`             |         | 🔌             |            | Requires extra setup; See [`mytracelight-log`]'s documentation.                                |
| `minidump`        |         | 🔌             |            | Linux, macOS and Windows only. See [`mytracelight-minidump`]'s documentation.                  |
| `slog`            |         | 🔌             |            | Requires extra setup; See [`mytracelight-slog`]'s documentation.                               |
| `reqwest`         | ✅      |                |            |                                                                                          |
| `native-tls`      | ✅      |                |            | `reqwest` must be enabled.                                                               |
| `rustls`          |         |                |            | `reqwest` must be enabled. `native-tls` must be disabled via `default-features = false`. |
| `ureq`            |         |                |            | `ureq` transport support using `rustls` by default                                       |
| `ureq-native-tls` |         |                |            |                                                                                          |
| `curl`            |         |                |            |                                                                                          |
| `actix`           |         | 🔌             |            | Requires extra setup; See [`mytracelight-actix`]'s documentation.                              |
| `tower`           |         | 🔌             |            | Requires extra setup; See [`mytracelight-tower`]'s documentation.                              |
| `tracing`         |         | 🔌             |            | Requires extra setup; See [`mytracelight-tracing`]'s documentation.                            |
| `opentelemetry`   |         | 🔌             |            | Requires extra setup; See [`mytracelight-opentelemetry`]'s documentation.                      |

[`mytracelight-log`]: https://crates.io/crates/mytracelight-log
[`mytracelight-minidump`]: https://crates.io/crates/mytracelight-minidump
[`mytracelight-slog`]: https://crates.io/crates/mytracelight-slog
[`mytracelight-actix`]: https://crates.io/crates/mytracelight-actix
[`mytracelight-tower`]: https://crates.io/crates/mytracelight-tower
[`mytracelight-tracing`]: https://crates.io/crates/mytracelight-tracing
[`mytracelight-opentelemetry`]: https://crates.io/crates/mytracelight-opentelemetry

### Default features
- `backtrace`: Enables backtrace support.
- `contexts`: Enables capturing device, OS, and Rust contexts.
- `panic`: Enables support for capturing panics.
- `transport`: Enables the default transport, which is currently `reqwest` with `native-tls`.
- `debug-images`: Enables capturing metadata about the loaded shared libraries.
- `logs`: Enables structured log capture APIs and support in the `log` and `tracing` integrations.
- `metrics`: Enables metric capture APIs.

### Debugging/Testing
- `anyhow`: Enables support for the `anyhow` crate.
- `test`: Enables testing support.

### Metrics
- `metrics`: Enables [`mytracelight::metrics`](https://docs.rs/mytracelight/0.49.6/mytracelight/crate::metrics) APIs for counters, gauges, and
  distributions.

### Logging
- `log`: Enables support for the `log` crate.
- `slog`: Enables support for the `slog` crate.

### Transports
- `reqwest`: **Default**. Enables the `reqwest` transport.
- `native-tls`: **Default**. Uses the `native-tls` crate. This only affects the `reqwest` transport.
- `rustls`: Enables `rustls` support for `reqwest`. Please note that `native-tls` is a default
  feature, and `default-features = false` must be set to completely disable building `native-tls`
  dependencies.
- `curl`: Enables the `curl` transport.
- `ureq`: Enables the `ureq` transport using `rustls`.
- `ureq-native-tls`: Enables the `ureq` transport using `native-tls`.

### Integrations
- `actix`: Enables support for the `actix-web` crate.
- `minidump`: Captures native crashes as minidumps. Linux, macOS and Windows only.
- `tower`: Enables support for the `tower` crate and those using it.
- `tracing`: Enables support for the `tracing` crate and those using it.
- `opentelemetry`: Enables support for the `opentelemetry` and `opentelemetry-sdk` crates.

## Resources

- [MyTraceLight Rust SDK documentation](https://app.mytracelight.my.id/docs/platforms/rust)

## License

Licensed under the MIT License. See LICENSE for copyright notices.
