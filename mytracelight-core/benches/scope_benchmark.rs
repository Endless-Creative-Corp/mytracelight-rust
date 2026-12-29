#![expect(
    missing_docs,
    reason = "criterion_group! emits an undocumented public fn"
)]

//! MyTraceLight Scope Benchmarks
//!
//! Run the benchmarks with:
//!
//! ```text
//! $ cargo bench -p mytracelight-core
//! ```
//!
//! We have the following tests:
//! * [`scope_with_breadcrumbs`]
//! * [`scope_with_tags`]
//!
//! We do test the following permutations:
//! * No active Hub is bound, meaning most API functions will just noop
//! * Doing scope manipulation with an active Hub, but *not* capturing any messages
//! * Doing scope manipulation with an active Hub, and capturing messages, discarding
//!   them in the transport layer.
//!
//! # Testing the minimal API
//! Due to our circular dev-dependency on `mytracelight`, we will *always* run with the
//! `client` feature. To test without it, one needs to comment the circular dependency
//! before running the benchmark.

use std::ops::Range;
#[cfg(feature = "client")]
use std::sync::Arc;

use criterion::{criterion_group, criterion_main, Criterion};
use mytracelight::protocol::Breadcrumb;
#[cfg(not(feature = "client"))]
use mytracelight_core as mytracelight;

/// Tests Scopes with Breadcrumbs
///
/// This uses the [`mytracelight::add_breadcrumb`] API in *callback mode*, which means
/// it is essentially a noop when the current Hub is inactive.
fn scope_with_breadcrumbs(capture: bool) {
    add_breadcrumbs(0..50);

    if capture {
        mytracelight::capture_message("capturing on outer scope", mytracelight::Level::Info);
    }

    mytracelight::with_scope(
        |_| (),
        || {
            // 50 + 70 exceeds the default max_breadcrumbs of 100
            add_breadcrumbs(50..120);

            if capture {
                mytracelight::capture_message(
                    "capturing within a nested scope",
                    mytracelight::Level::Info,
                );
            }
        },
    );

    mytracelight::configure_scope(|scope| scope.clear());
}

/// This does multiple nested [`mytracelight::with_scope`] calls that manipulates breadcrumbs
fn outer_scope_with_breadcrumbs() {
    mytracelight::with_scope(
        |_| (),
        || {
            add_breadcrumbs(20..50);
            mytracelight::with_scope(
                |_| (),
                || {
                    add_breadcrumbs(50..80);
                },
            )
        },
    )
}

/// Tests Scopes with Tags
///
/// This uses the [`mytracelight::Scope::set_tag`] function to define, and then overwrite/extend
/// the set of tags.
fn scope_with_tags(capture: bool) {
    mytracelight::configure_scope(|scope| add_tags(scope, 0..20));

    if capture {
        mytracelight::capture_message("capturing on outer scope", mytracelight::Level::Info);
    }

    mytracelight::with_scope(
        |scope| {
            // since this is a hashmap, we basically overwrite 10, and add 10 new tags
            add_tags(scope, 10..30)
        },
        || {
            if capture {
                mytracelight::capture_message(
                    "capturing within a nested scope",
                    mytracelight::Level::Info,
                );
            }
        },
    );

    mytracelight::configure_scope(|scope| scope.clear());
}

/// This does multiple nested [`mytracelight::with_scope`] calls that manipulates tags
fn outer_scope_with_tags() {
    mytracelight::with_scope(
        |scope| add_tags(scope, 20..22),
        || mytracelight::with_scope(|scope| add_tags(scope, 22..24), || {}),
    )
}

/// Adds a bunch of breadcrumbs
fn add_breadcrumbs(range: Range<usize>) {
    for i in range {
        mytracelight::add_breadcrumb(|| Breadcrumb {
            message: Some(format!("Breadcrumb {}", i)),
            ..Default::default()
        });
    }
}

/// Adds a bunch of tags
fn add_tags(scope: &mut mytracelight::Scope, range: Range<usize>) {
    for i in range {
        scope.set_tag(&format!("tag {}", i), format!("tag value {}", i));
    }
}

/// Returns a new *active* [`mytracelight::Hub`] which discards Events in the Transport.
#[cfg(feature = "client")]
fn discarding_hub() -> mytracelight::Hub {
    struct NoopTransport;

    impl mytracelight::Transport for NoopTransport {
        fn send_envelope(&self, envelope: mytracelight::Envelope) {
            drop(envelope)
        }
    }

    let client = Arc::new(mytracelight::Client::from(
        mytracelight::ClientOptions::new()
            .dsn("https://public@mytracelight.invalid/1")
            .transport(Arc::new(NoopTransport)),
    ));
    let scope = Arc::new(mytracelight::Scope::default());
    mytracelight::Hub::new(Some(client), scope)
}

fn scope_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("scoped-tags");

    group.bench_function("no-client", |b| b.iter(|| scope_with_tags(true)));
    #[cfg(feature = "client")]
    {
        group.bench_function("with-client", |b| {
            let hub = Arc::new(discarding_hub());
            mytracelight::Hub::run(hub, || b.iter(|| scope_with_tags(false)))
        });
        group.bench_function("dropping-client", |b| {
            let hub = Arc::new(discarding_hub());
            mytracelight::Hub::run(hub, || b.iter(|| scope_with_tags(true)))
        });
        group.bench_function("outer-scope", |b| {
            let hub = Arc::new(discarding_hub());
            mytracelight::configure_scope(|scope| add_tags(scope, 0..20));
            mytracelight::Hub::run(hub, || b.iter(outer_scope_with_tags))
        });
    }

    group.finish();

    let mut group = c.benchmark_group("scoped-breadcrumbs");

    group.bench_function("no-client", |b| b.iter(|| scope_with_breadcrumbs(true)));
    #[cfg(feature = "client")]
    {
        group.bench_function("with-client", |b| {
            let hub = Arc::new(discarding_hub());
            mytracelight::Hub::run(hub, || b.iter(|| scope_with_breadcrumbs(false)))
        });
        group.bench_function("dropping-client", |b| {
            let hub = Arc::new(discarding_hub());
            mytracelight::Hub::run(hub, || b.iter(|| scope_with_breadcrumbs(true)))
        });
        group.bench_function("outer-scope", |b| {
            let hub = Arc::new(discarding_hub());
            add_breadcrumbs(0..20);
            mytracelight::Hub::run(hub, || b.iter(outer_scope_with_breadcrumbs))
        });
    }

    group.finish();
}

criterion_group!(benches, scope_benchmark);
criterion_main!(benches);
