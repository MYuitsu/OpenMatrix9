// SPDX-License-Identifier: LGPL-2.1-or-later
//! One nonblocking window clock. Input wakes the UI independently of heavy scene draws.
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

/// Keep remote compositor/VSync waits out of the CAD frame clock. AutoNoVsync
/// selects a supported nonblocking mode (and retains wgpu's supported fallback).
/// Local sessions keep VSync; the override is for same-binary pacing diagnostics.
pub fn surface_present_mode(remote_session: bool, diagnostic_override: Option<&str>) -> eframe::wgpu::PresentMode {
    let avoid_vsync = match diagnostic_override {
        Some("auto-vsync") => false,
        Some("auto-no-vsync") => true,
        _ => remote_session,
    };
    if avoid_vsync { eframe::wgpu::PresentMode::AutoNoVsync }
    else { eframe::wgpu::PresentMode::AutoVsync }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PreviewQuality {
    #[default]
    Q0,
    Q1,
    Q2,
    Q3,
}
impl PreviewQuality {
    pub fn scale(self) -> f32 {
        match self {
            Self::Q0 => 1.,
            Self::Q1 => 0.85,
            Self::Q2 => 0.7,
            Self::Q3 => 0.5,
        }
    }
    pub fn samples(self) -> u32 {
        match self {
            Self::Q0 | Self::Q1 => 4,
            _ => 1,
        }
    }
    pub fn pixels(self) -> f64 {
        match self {
            Self::Q0 => 0.5,
            Self::Q1 => 1.,
            Self::Q2 => 2.,
            Self::Q3 => 4.,
        }
    }
    pub fn index(self) -> u8 {
        match self {
            Self::Q0 => 0,
            Self::Q1 => 1,
            Self::Q2 => 2,
            Self::Q3 => 3,
        }
    }
}
/// Accept an early native callback within the measured UI submission cost.
/// The absolute deadline still advances by one full period per scene draw.
pub(crate) fn dispatch_lead(hz: u32) -> Duration {
    Duration::from_millis(if hz == 60 { 3 } else { 1 })
}

pub struct WindowFrameScheduler {
    hz: u32,
    fixed: bool,
    pub quality: PreviewQuality,
    next: Option<Instant>,
    last: Option<Instant>,
    pub interval: Option<Duration>,
    history: VecDeque<(Instant, f64, bool)>,
    switched: Instant,
    recovery: Option<Instant>,
}
impl WindowFrameScheduler {
    pub fn from_env() -> Self {
        let hz = std::env::var("LAMYNUS_FRAME_HZ")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite());
        Self::new(hz, Instant::now())
    }
    pub fn new(fixed: Option<f64>, now: Instant) -> Self {
        let fixed = fixed.filter(|v| matches!(*v, 24. | 30. | 60.));
        Self {
            hz: fixed.map_or(60, |v| v as u32),
            fixed: fixed.is_some(),
            quality: PreviewQuality::Q0,
            next: None,
            last: None,
            interval: None,
            history: VecDeque::new(),
            switched: now,
            recovery: None,
        }
    }
    pub fn hz(&self) -> u32 {
        self.hz
    }
    pub fn target(&self) -> Duration {
        Duration::from_secs_f64(1. / self.hz as f64)
    }
    pub fn due(&self, now: Instant) -> bool {
        // Winit/vsync may deliver the frame a fraction early. Refusing that opportunity would
        // present the cached image and postpone a ready camera by an entire refresh interval.
        // This is CPU dispatch lead, never future camera sampling; the absolute cadence stays fixed.
        self.next.is_none_or(|n| {
            now >= n || n.saturating_duration_since(now) <= dispatch_lead(self.hz)
        })
    }
    /// Called once per rendered window frame, never from a pane or a layout retry.
    pub fn begin(&mut self, now: Instant) {
        self.interval = self.last.map(|last| now.saturating_duration_since(last));
        self.last = Some(now);
        let period = self.target();
        let mut next = self.next.unwrap_or(now) + period;
        if next <= now {
            next = now + period;
        }
        self.next = Some(next);
    }
    pub fn idle(&mut self) {
        self.last = None;
        self.next = None;
        self.interval = None;
        self.recovery = None;
        self.history.clear();
    }
    pub fn reset_quality_feedback(&mut self) {
        self.recovery = None;
        self.history.clear();
    }
    pub fn wait(&self, now: Instant) -> Duration {
        self.next.map_or(Duration::ZERO, |n| {
            n.saturating_duration_since(now)
                .saturating_sub(Duration::from_millis(1))
        })
    }
    pub fn observe(&mut self, now: Instant, work: Duration) {
        // VSync delivery jitter can alternate early and late frames while still
        // presenting every refresh. Count a missed slot at the midpoint to
        // the next refresh. Actual CPU/GPU work still has a one-period budget.
        let period = self.target();
        let late = self.interval.is_some_and(|dt| dt >= period + period / 2);
        self.observe_load(now, work, late);
    }
    pub fn observe_load(&mut self, now: Instant, work: Duration, missed: bool) {
        let ms = work.as_secs_f64() * 1000.;
        let budget = self.target().as_secs_f64() * 1000.;
        let late = missed || ms > budget;
        self.history.push_back((now, ms, late));
        while self
            .history
            .front()
            .is_some_and(|(t, _, _)| now.saturating_duration_since(*t) > Duration::from_secs(1))
        {
            self.history.pop_front();
        }
        if self.fixed {
            return;
        }
        let can_switch = now.saturating_duration_since(self.switched) >= Duration::from_secs(5);
        let full_window = self.history.front().is_some_and(|(t, _, _)| {
            now.saturating_duration_since(*t) >= Duration::from_millis(900)
        });
        if self.hz > 24
            && full_window
            && self.history.iter().filter(|r| r.2).count() * 5 > self.history.len()
            && can_switch
        {
            self.hz = if self.hz == 60 && self.history.iter().filter(|r| r.1 > 33.).count() * 5 <= self.history.len() { 30 } else { 24 };
            self.switched = now;
            self.recovery = None;
        }
        if self.hz < 60 && full_window {
            let mut work: Vec<_> = self.history.iter().map(|r| r.1).collect();
            work.sort_by(f64::total_cmp);
            let fast =
                !work.is_empty() && work[((work.len() - 1) as f64 * 0.95).ceil() as usize] <= if self.hz == 24 { 25. } else { 12. };
            if !fast {
                self.recovery = None;
            } else {
                let start = *self.recovery.get_or_insert(now);
                if now.saturating_duration_since(start) >= Duration::from_secs(3) && can_switch {
                    self.hz = if self.hz == 24 { 30 } else { 60 };
                    self.switched = now;
                    self.recovery = None;
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deadlines_do_not_sleep_or_inherit_idle() {
        let now = Instant::now();
        let mut s = WindowFrameScheduler::new(Some(30.), now);
        s.begin(now);
        assert!(!s.due(now));
        assert!(s.due(now + Duration::from_secs(1)));
        s.begin(now + Duration::from_secs(1));
        assert!(s.wait(now + Duration::from_secs(1)) <= s.target());
        s.idle();
        s.begin(now + Duration::from_secs(20));
        assert!(s.interval.is_none());
    }
    #[test]
    fn sustained_load_preserves_full_resolution_and_antialiasing() {
        let now = Instant::now();
        let mut s = WindowFrameScheduler::new(None, now);
        for i in 0..200 {
            s.observe(
                now + Duration::from_millis(i * 40),
                Duration::from_millis(50),
            );
            assert_eq!(s.quality.scale(), 1.0);
            assert_eq!(s.quality.samples(), 4);
        }
        assert_eq!(s.hz(), 24);
    }
    #[test]
    fn invalid_hz_never_panics() {
        let s = WindowFrameScheduler::new(Some(f64::NAN), Instant::now());
        assert_eq!(s.hz(), 60);
        assert_eq!(
            WindowFrameScheduler::new(Some(60.), Instant::now()).hz(),
            60
        );
    }
    #[test]
    fn auto_fallback_and_recovery_require_sustained_windows() {
        let now = Instant::now();
        let mut s = WindowFrameScheduler::new(None, now);
        for i in 0..=360 {
            s.observe_load(
                now + Duration::from_millis(i * 34),
                Duration::from_millis(40),
                true,
            );
        }
        assert_eq!(s.hz(), 24);
        for i in 1..=280 {
            s.observe_load(
                now + Duration::from_millis(12240 + i * 42),
                Duration::from_millis(5),
                false,
            );
        }
        assert_eq!(s.hz(), 60);
        s.idle();
        assert!(s.recovery.is_none());
        assert!(s.history.is_empty());
    }
}
