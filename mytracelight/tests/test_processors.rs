#![expect(missing_docs, reason = "predates lint enforcement")]
#![cfg(feature = "test")]
#![allow(clippy::unnecessary_wraps)]

#[test]
fn test_event_processors() {
    let events = mytracelight::test::with_captured_events(|| {
        mytracelight::configure_scope(|scope| {
            scope.set_tag("worker", "worker1");
            scope.add_event_processor(|mut event| {
                event.user = Some(mytracelight::User {
                    email: Some("foo@example.com".into()),
                    ..Default::default()
                });
                Some(event)
            });
        });
        mytracelight::capture_message("Hello World!", mytracelight::Level::Warning);
    });

    assert_eq!(events.len(), 1);
    let event = events.into_iter().next().unwrap();

    assert_eq!(
        event.user,
        Some(mytracelight::User {
            email: Some("foo@example.com".into()),
            ..Default::default()
        })
    );
}

#[test]
fn test_before_callbacks() {
    fn before_send(
        mut evt: mytracelight::protocol::Event<'static>,
    ) -> Option<mytracelight::protocol::Event<'static>> {
        evt.logger = Some("muh_logger".into());
        Some(evt)
    }

    fn before_breadcrumb(mut crumb: mytracelight::Breadcrumb) -> Option<mytracelight::Breadcrumb> {
        crumb.message = Some(format!("{} aha!", crumb.message.unwrap()));
        Some(crumb)
    }

    let events = mytracelight::test::with_captured_events_options(
        || {
            mytracelight::add_breadcrumb(mytracelight::Breadcrumb {
                message: Some("Testing".into()),
                ..Default::default()
            });
            mytracelight::capture_message("Hello World!", mytracelight::Level::Warning);
        },
        mytracelight::ClientOptions::new()
            .before_send(before_send)
            .before_breadcrumb(before_breadcrumb),
    );

    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!(event.logger.as_ref().unwrap(), "muh_logger");
    assert_eq!(
        event.breadcrumbs[0].message.as_ref().unwrap(),
        "Testing aha!"
    );
}

#[test]
fn test_before_event_callback_drop() {
    fn before_send(
        _evt: mytracelight::protocol::Event<'static>,
    ) -> Option<mytracelight::protocol::Event<'static>> {
        None
    }

    let events = mytracelight::test::with_captured_events_options(
        || {
            mytracelight::add_breadcrumb(mytracelight::Breadcrumb {
                message: Some("Testing".into()),
                ..Default::default()
            });
            mytracelight::capture_message("Hello World!", mytracelight::Level::Warning);
        },
        mytracelight::ClientOptions::new().before_send(before_send),
    );

    assert_eq!(events.len(), 0);
}

#[test]
fn test_before_breadcrumb_callback_drop() {
    fn before_breadcrumb(_crumb: mytracelight::Breadcrumb) -> Option<mytracelight::Breadcrumb> {
        None
    }

    let events = mytracelight::test::with_captured_events_options(
        || {
            mytracelight::add_breadcrumb(mytracelight::Breadcrumb {
                message: Some("Testing".into()),
                ..Default::default()
            });
            mytracelight::capture_message("Hello World!", mytracelight::Level::Warning);
        },
        mytracelight::ClientOptions::new().before_breadcrumb(before_breadcrumb),
    );

    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!(event.message.as_ref().unwrap(), "Hello World!");
    assert_eq!(event.breadcrumbs.len(), 0);
}
