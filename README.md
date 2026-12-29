<p align="center">
  <a href="https://mytracelight.my.id/?utm_source=github&utm_medium=logo" target="_blank">
    <b>MyTraceLight</b>
  </a>
</p>

# MyTraceLight SDK for Rust

[![Build Status](https://github.com/Endless-Creative-Corp/mytracelight-rust/workflows/CI/badge.svg)](https://github.com/Endless-Creative-Corp/mytracelight-rust/actions?workflow=CI)

This workspace contains various crates that provide support for logging events and errors / panics to the
[MyTraceLight](https://mytracelight.my.id/) error logging service.

- [mytracelight](./mytracelight) [![crates.io](https://img.shields.io/crates/v/mytracelight.svg)](https://crates.io/crates/mytracelight)
  [![docs.rs](https://docs.rs/mytracelight/badge.svg)](https://docs.rs/mytracelight)

  The main `mytracelight` crate aimed at application users that want to log events to mytracelight.

- [mytracelight-actix](./mytracelight-actix)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-actix.svg)](https://crates.io/crates/mytracelight-actix)
  [![docs.rs](https://docs.rs/mytracelight-actix/badge.svg)](https://docs.rs/mytracelight-actix)

  An integration for the `actix-web (3.0+)` framework.

- [mytracelight-anyhow](./mytracelight-anyhow)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-anyhow.svg)](https://crates.io/crates/mytracelight-anyhow)
  [![docs.rs](https://docs.rs/mytracelight-anyhow/badge.svg)](https://docs.rs/mytracelight-anyhow)

  An integration for `anyhow` errors.

- [mytracelight-backtrace](./mytracelight-backtrace)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-backtrace.svg)](https://crates.io/crates/mytracelight-backtrace)
  [![docs.rs](https://docs.rs/mytracelight-backtrace/badge.svg)](https://docs.rs/mytracelight-backtrace)

  A utility crate that creates and processes backtraces.

- [mytracelight-contexts](./mytracelight-contexts)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-contexts.svg)](https://crates.io/crates/mytracelight-contexts)
  [![docs.rs](https://docs.rs/mytracelight-contexts/badge.svg)](https://docs.rs/mytracelight-contexts)

  An integration that provides `os`, `device` and `rust` contexts.

- [mytracelight-core](./mytracelight-core)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-core.svg)](https://crates.io/crates/mytracelight-core)
  [![docs.rs](https://docs.rs/mytracelight-core/badge.svg)](https://docs.rs/mytracelight-core)

  The core of `mytracelight`, which can be used to instrument code, and to write integrations that generate events or hook
  into event processing.

- [mytracelight-debug-images](./mytracelight-debug-images)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-debug-images.svg)](https://crates.io/crates/mytracelight-debug-images)
  [![docs.rs](https://docs.rs/mytracelight-debug-images/badge.svg)](https://docs.rs/mytracelight-debug-images)

  An integration that adds a list of loaded libraries to events.

- [mytracelight-log](./mytracelight-log)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-log.svg)](https://crates.io/crates/mytracelight-log)
  [![docs.rs](https://docs.rs/mytracelight-log/badge.svg)](https://docs.rs/mytracelight-log)

  An integration for the `log` and `env_logger` crate.

- [mytracelight-minidump](./mytracelight-minidump)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-minidump.svg)](https://crates.io/crates/mytracelight-minidump)
  [![docs.rs](https://docs.rs/mytracelight-minidump/badge.svg)](https://docs.rs/mytracelight-minidump)

  An integration for capturing native crashes as minidumps.

- [mytracelight-opentelemetry](./mytracelight-opentelemetry)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-opentelemetry.svg)](https://crates.io/crates/mytracelight-opentelemetry)
  [![docs.rs](https://docs.rs/mytracelight-opentelemetry/badge.svg)](https://docs.rs/mytracelight-opentelemetry) 

  An integration for the `opentelemetry` crate.

- [mytracelight-panic](./mytracelight-panic)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-panic.svg)](https://crates.io/crates/mytracelight-panic)
  [![docs.rs](https://docs.rs/mytracelight-panic/badge.svg)](https://docs.rs/mytracelight-panic)

  An integration for capturing and logging panics.

- [mytracelight-slog](./mytracelight-slog)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-slog.svg)](https://crates.io/crates/mytracelight-slog)
  [![docs.rs](https://docs.rs/mytracelight-slog/badge.svg)](https://docs.rs/mytracelight-slog)

  An integration for the `slog` crate.

- [mytracelight-tracing](./mytracelight-tracing)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-tracing.svg)](https://crates.io/crates/mytracelight-tracing)
  [![docs.rs](https://docs.rs/mytracelight-tracing/badge.svg)](https://docs.rs/mytracelight-tracing)

  An integration for the `tracing` crate.

- [mytracelight-types](./mytracelight-types)
  [![crates.io](https://img.shields.io/crates/v/mytracelight-types.svg)](https://crates.io/crates/mytracelight-types)
  [![docs.rs](https://docs.rs/mytracelight-types/badge.svg)](https://docs.rs/mytracelight-types)

  Contains types for the MyTraceLight v7 protocol as well as other common types.

**Note**: Until the _1.0_ release, the crates in this repository are considered work in progress and do not follow
semver semantics. Between minor releases, we might occasionally introduce breaking changes while we are exploring the
best API and adding new features.

## Requirements

We currently only verify this crate against a recent version of MyTraceLight hosted on [mytracelight.my.id](https://mytracelight.my.id/), but it
should also work with recent self-hosted MyTraceLight versions.

The **Minimum Supported Rust Version** is currently at _1.89.0_.
The MyTraceLight crates tries to support a _6 months_ old Rust version at time of release,
and the MSRV will be increased in accordance with its dependencies.

## Resources

- Follow [@mytracelight](https://x.com/mytracelight) on X for updates.
