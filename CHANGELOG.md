# Changelog

## 1.0.0

First MyTraceLight release.

- Traces travel in the `mytracelight-trace` header and in `mytracelight-*` baggage members.
- Requests authenticate with `X-MyTraceLight-Auth`; `X-MyTraceLight-Rate-Limits` tells the SDK when to slow down.
- Attributes set by the SDK start with `mytracelight.`, for example `mytracelight.op` and `mytracelight.release`.
- To continue a trace, both services need a MyTraceLight SDK; the W3C `traceparent` header is not supported yet.
- `mytracelight-tracing` takes the operation of a span from the field `mytracelight.op`.
