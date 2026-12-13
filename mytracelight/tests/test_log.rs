#![expect(missing_docs, reason = "predates lint enforcement")]
#![cfg(feature = "test")]

#[test]
fn test_log() {
    let logger = mytracelight_log::MyTraceLightLogger::new();

    log::set_boxed_logger(Box::new(logger))
        .map(|()| log::set_max_level(log::LevelFilter::Info))
        .unwrap();

    let events = mytracelight::test::with_captured_events(|| {
        mytracelight::configure_scope(|scope| {
            scope.set_tag("worker", "worker1");
        });

        log::info!("Hello World!");
        log::error!("Shit's on fire yo");
    });

    assert_eq!(events.len(), 1);
    let event = events.into_iter().next().unwrap();

    assert_eq!(event.tags["worker"], "worker1");
    assert_eq!(event.level, mytracelight::Level::Error);
    assert_eq!(event.breadcrumbs[0].level, mytracelight::Level::Info);
    assert_eq!(event.breadcrumbs[0].message, Some("Hello World!".into()));
}

#[test]
fn test_slog() {
    let drain = mytracelight_slog::MyTraceLightDrain::new(slog::Discard);
    let root = slog::Logger::root(drain, slog::o!());

    let events = mytracelight::test::with_captured_events(|| {
        mytracelight::configure_scope(|scope| {
            scope.set_tag("worker", "worker1");
        });

        slog::info!(root, "Hello World!");
        slog::error!(root, "Shit's on fire yo");
    });

    assert_eq!(events.len(), 1);
    let event = events.into_iter().next().unwrap();

    assert_eq!(event.tags["worker"], "worker1");
    assert_eq!(event.level, mytracelight::Level::Error);
    assert_eq!(event.breadcrumbs[0].level, mytracelight::Level::Info);
    assert_eq!(event.breadcrumbs[0].message, Some("Hello World!".into()));
}
