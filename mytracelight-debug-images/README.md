<p align="center">
  <a href="https://mytracelight.my.id/?utm_source=github&utm_medium=logo" target="_blank">
    <b>MyTraceLight</b>
  </a>
</p>

# MyTraceLight Rust SDK: mytracelight-debug-images

The MyTraceLight Debug Images integration.

The [`DebugImagesIntegration`] adds metadata about the loaded shared
libraries to MyTraceLight [`Event`]s.

## Configuration

The integration by default attaches this information to all [`Event`]s, but
a custom filter can be defined as well.

```rust
use mytracelight_core::Level;
let integration = mytracelight_debug_images::DebugImagesIntegration::new()
    .filter(|event| event.level >= Level::Warning);
```

[`Event`]: https://docs.rs/mytracelight-debug-images/0.49.6/mytracelight_debug_images/mytracelight_core::protocol::Event

## Resources

- [MyTraceLight Rust SDK documentation](https://app.mytracelight.my.id/docs/platforms/rust)

## License

Licensed under the MIT License. See LICENSE for copyright notices.
