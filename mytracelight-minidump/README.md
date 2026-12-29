<p align="center">
  <a href="https://mytracelight.my.id/?utm_source=github&utm_medium=logo" target="_blank">
    <b>MyTraceLight</b>
  </a>
</p>

# MyTraceLight Rust SDK: mytracelight-minidump

Captures native crashes as minidumps in a separate process and sends
them to MyTraceLight as attachments.

Add [`MinidumpIntegration`] to your [`ClientOptions`]. The integration
does all of its work inside `mytracelight::init`:

- In the app process it spawns a crash reporter process and keeps the
  handle for the life of the client.
- In the crash reporter process it never returns. It builds its own
  client from the same options, runs the minidump server, and exits.

```rust
let _guard = mytracelight::init(
    mytracelight::ClientOptions::new()
        .dsn("https://your-dsn@mytracelight.my.id/0")
        .add_integration(
            mytracelight_minidump::MinidumpIntegration::new()
                .crashes_dir("/var/lib/my-app/crashes"),
        ),
);
// Only the app process reaches here.
```

Code before `mytracelight::init` runs in both processes, because the crash
reporter re-executes the current binary. Build the integration and call
[`MinidumpIntegration::is_crash_reporter_process`] on it to skip work
that should run only in the app process.

Initialise the minidump integration once per process. It runs a single
crash reporter for the whole process; there is no per-client isolation.
Only the first initialization that has a DSN starts the reporter; later
calls do nothing.

## Scope sync

Scope changes do not cross the process boundary on their own. Send them
to the crash reporter through the integration:

```rust
mytracelight::with_integration(|minidump: &mytracelight_minidump::MinidumpIntegration, _| {
    minidump.set_user(Some(user.clone()));
});
```

## Platforms

`mytracelight-minidump` builds on Linux, macOS and Windows only.

## Resources

- [MyTraceLight Rust SDK documentation](https://app.mytracelight.my.id/docs/platforms/rust)

## License

Licensed under the MIT License. See LICENSE for copyright notices.
