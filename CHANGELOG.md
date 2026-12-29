# Changelog

## Unreleased

### Breaking Changes

- Wire names now use the MyTraceLight name: the `mytracelight-trace` header, `mytracelight-*` baggage members, the
  `X-MyTraceLight-Auth` and `X-MyTraceLight-Rate-Limits` headers and the `application/vnd.mytracelight.items.*` content
  types. Trace continuation needs MyTraceLight SDKs with these names on both sides. This SDK does not read or send the
  W3C `traceparent` header.
- Attributes and span data set by the SDK are renamed to `mytracelight.*` (for example `mytracelight.release`,
  `mytracelight.environment`, `mytracelight.origin` and `mytracelight.sdk.name`).
- `mytracelight-tracing`: the special span field for the operation is now `mytracelight.op`.
- `mytracelight-types`: `Auth` parses and writes `mytracelight_*` keys only.

## 0.49.6

- Current version of the MyTraceLight Rust SDK.
