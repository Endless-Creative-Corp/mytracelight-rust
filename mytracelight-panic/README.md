<p align="center">
  <a href="https://mytracelight.my.id/?utm_source=github&utm_medium=logo" target="_blank">
    <b>MyTraceLight</b>
  </a>
</p>

# MyTraceLight Rust SDK: mytracelight-panic

The MyTraceLight Panic handler integration.

The `PanicIntegration`, which is enabled by default in `mytracelight`, installs a
panic handler that will automatically dispatch all errors to MyTraceLight that
are caused by a panic.
Additionally, panics are forwarded to the previously registered panic hook.

## Configuration

The panic integration can be configured with an additional extractor, which
might optionally create a mytracelight `Event` out of a `PanicHookInfo`.

```rust
let integration = mytracelight_panic::PanicIntegration::default().add_extractor(|info| None);
```

## Resources

- [MyTraceLight Rust SDK documentation](https://app.mytracelight.my.id/docs/platforms/rust)

## License

Licensed under the MIT License. See LICENSE for copyright notices.
