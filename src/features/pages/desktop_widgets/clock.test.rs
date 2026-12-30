use gpui_kit::TestAppContext;

use super::{ClockWidget, clock_parts};

#[gpui_kit::test]
fn a_tick_notifies_only_when_the_shown_text_changes(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let (clock, cx) = cx.add_window_view(ClockWidget::new);
    cx.run_until_parked();
    let notifications = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let counter = notifications.clone();
    cx.update(|_, cx| {
        cx.observe(&clock, move |_, _| counter.set(counter.get() + 1))
            .detach();
    });

    cx.update(|_, cx| {
        clock.update(cx, |clock, cx| {
            let shown = (clock.time.clone(), clock.date.clone());
            clock.tick(shown, cx);
        })
    });
    cx.run_until_parked();
    assert_eq!(notifications.get(), 0, "the same minute repaints nothing");

    cx.update(|_, cx| {
        clock.update(cx, |clock, cx| {
            clock.tick(("24:00".into(), clock.date.clone()), cx);
        })
    });
    cx.run_until_parked();
    assert_eq!(notifications.get(), 1);
    cx.update(|_, cx| assert_eq!(clock.read(cx).time, "24:00"));
}

#[test]
fn clock_parts_formats_24h_time_and_the_iso_date_of_the_same_instant() {
    let now = chrono::DateTime::parse_from_rfc3339("2026-10-14T09:05:07+00:00").unwrap();
    let (time, date) = clock_parts(now);
    assert_eq!(time, "09:05");
    assert_eq!(date, "2026-10-14");
}

#[test]
fn clock_parts_rolls_the_date_at_zone_midnight() {
    let now = chrono::DateTime::parse_from_rfc3339("2026-01-02T23:59:00+00:00").unwrap();
    let (time, date) = clock_parts(now);
    assert_eq!(time, "23:59");
    assert_eq!(date, "2026-01-02");
}
