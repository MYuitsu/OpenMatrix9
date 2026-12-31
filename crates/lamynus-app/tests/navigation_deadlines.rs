// SPDX-License-Identifier: LGPL-2.1-or-later
use lamynus_app::frame_scheduler::WindowFrameScheduler;
use std::time::{Duration, Instant};
#[test]
fn fractionally_early_vsync_does_not_double_the_camera_interval() {
    let origin = Instant::now();
    let mut scheduler = WindowFrameScheduler::new(Some(30.), origin);
    scheduler.begin(origin);
    for frame in 1..=120 {
        let delivery =
            origin + Duration::from_secs_f64(frame as f64 / 30.) - Duration::from_micros(300);
        assert!(
            scheduler.due(delivery),
            "frame {frame} must use the early delivery"
        );
        scheduler.begin(delivery);
        assert!(
            !scheduler.due(delivery + Duration::from_millis(1)),
            "cannot dispatch a second frame in the same slot"
        );
    }
}

#[test]
fn early_sixty_hz_callbacks_after_a_late_present_do_not_skip_another_refresh() {
    let origin = Instant::now();
    let mut scheduler = WindowFrameScheduler::new(None, origin);
    scheduler.begin(origin);
    // The compositor can return after 19 ms, then catch up in just 14 ms.
    // A 1 ms lead loses that second slot when the clock was recently reset.
    for slot in 1..=180 {
        let early = if slot % 2 == 0 { 2_500 } else { 0 };
        let now = origin + Duration::from_secs_f64(slot as f64 / 60.) - Duration::from_micros(early);
        assert!(scheduler.due(now), "lost slot {slot}");
        scheduler.begin(now);
        assert!(!scheduler.due(now + Duration::from_millis(8)));
    }
    let mut clock = WindowFrameScheduler::new(None, origin);
    clock.begin(origin);
    let mut count = 0;
    for ms in 1..=3000 {
        let now = origin + Duration::from_millis(ms);
        if clock.due(now) {
            clock.begin(now);
            count += 1;
        }
    }
    assert_eq!(count, 180);
}

#[test]
fn remote_presentation_uses_the_same_bounded_cad_clock() {
    use eframe::wgpu::PresentMode;
    use lamynus_app::frame_scheduler::surface_present_mode;
    assert_eq!(surface_present_mode(true, None), PresentMode::AutoNoVsync);
    assert_eq!(surface_present_mode(false, None), PresentMode::AutoVsync);
    assert_eq!(surface_present_mode(true, Some("auto-vsync")), PresentMode::AutoVsync);
    assert_eq!(surface_present_mode(false, Some("auto-no-vsync")), PresentMode::AutoNoVsync);
    let origin = Instant::now();
    let mut scheduler = WindowFrameScheduler::new(Some(30.), origin);
    scheduler.begin(origin);
    // A nonblocking surface can deliver input/repaints faster than 30 Hz.
    // Those deliveries must not turn into unrestricted scene submissions.
    let mut draws = 0;
    for ms in 1..=3000 {
        let now = origin + Duration::from_millis(ms);
        if scheduler.due(now) { scheduler.begin(now); draws += 1; }
    }
    assert!((89..=91).contains(&draws), "{draws} draws in three seconds");
}

#[test]
fn alternating_present_jitter_keeps_sixty_but_skipped_refreshes_slow_down() {
    let origin = Instant::now();
    let mut scheduler = WindowFrameScheduler::new(None, origin);
    let mut now = origin;
    scheduler.begin(now);
    for _ in 0..120 {
        for micros in [13_000, 20_333, 16_667] {
            now += Duration::from_micros(micros);
            scheduler.begin(now);
            scheduler.observe(now, Duration::from_millis(3));
        }
    }
    assert_eq!(scheduler.hz(), 60);
    for _ in 0..70 {
        now += Duration::from_millis(33);
        scheduler.begin(now);
        scheduler.observe(now, Duration::from_millis(3));
    }
    assert_eq!(scheduler.hz(), 30);
}

#[test]
fn automatic_cad_clock_protects_native_coverage_and_recovers_to_sixty() {
    let now = Instant::now();
    let mut scheduler = WindowFrameScheduler::new(None, now);
    assert_eq!(scheduler.hz(), 60);
    for (start_ms, work_ms, missed, expected) in [
        (0, 23, true, 30),
        (6000, 42, true, 24),
        (12000, 20, false, 30),
        (18000, 7, false, 60),
    ] {
        for step in 0..150 {
            scheduler.observe_load(
                now + Duration::from_millis(start_ms + 40 * step),
                Duration::from_millis(work_ms),
                missed,
            );
        }
        assert_eq!(scheduler.hz(), expected);
        assert_eq!(scheduler.quality.scale(), 1.);
        assert_eq!(scheduler.quality.samples(), 4);
    }
}
