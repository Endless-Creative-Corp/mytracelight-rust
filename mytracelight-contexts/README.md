<p align="center">
  <a href="https://mytracelight.my.id/?utm_source=github&utm_medium=logo" target="_blank">
    <b>MyTraceLight</b>
  </a>
</p>

# MyTraceLight Rust SDK: mytracelight-contexts

Adds Contexts to MyTraceLight Events.

This integration is enabled by default in `mytracelight` and adds `device`, `os`
and `rust` contexts to Events, and also sets a `server_name` if it is not
already defined.

## Examples

```rust
let integration = mytracelight_contexts::ContextIntegration::new().add_os(false);
let _mytracelight = mytracelight::init(mytracelight::ClientOptions::new().add_integration(integration));
```

## Resources

- [MyTraceLight Rust SDK documentation](https://app.mytracelight.my.id/docs/platforms/rust)

## License

Licensed under the MIT License. See LICENSE for copyright notices.
