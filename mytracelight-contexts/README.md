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

See the [Contexts Interface] documentation for more info.

## Examples

```rust
let integration = mytracelight_contexts::ContextIntegration::new().add_os(false);
let _mytracelight = mytracelight::init(mytracelight::ClientOptions::new().add_integration(integration));
```

[Contexts Interface]: https://docs.mytracelight.my.id/develop/sdk/event-payloads/contexts/

## Resources

License: MIT

- Follow [@mytracelight](https://x.com/mytracelight) on X for updates.
