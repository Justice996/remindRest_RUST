use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub enum Phase {
    Ready,
    Working { start: Instant, duration: Duration },
    Paused(Duration),
    Resting { start: Instant, duration: Duration },
}

pub struct Timer {
    pub phase: Phase,
    pub work: Duration,
    pub rest: Duration,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            phase: Phase::Ready,
            work: Duration::from_secs(25 * 60),
            rest: Duration::from_secs(5 * 60),
        }
    }
}

impl Timer {
    pub fn start_work(&mut self, now: Instant) {
        let duration = match self.phase {
            Phase::Paused(left) => left,
            _ => self.work,
        };
        self.phase = Phase::Working {
            start: now,
            duration,
        };
    }

    pub fn pause(&mut self, now: Instant) {
        if matches!(self.phase, Phase::Working { .. }) {
            self.phase = Phase::Paused(self.remaining(now));
        }
    }

    pub fn start_rest(&mut self, now: Instant) {
        self.phase = Phase::Resting {
            start: now,
            duration: self.rest,
        };
    }

    pub fn is_resting(&self) -> bool {
        matches!(self.phase, Phase::Resting { .. })
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        match self.phase {
            Phase::Ready => self.work,
            Phase::Paused(left) => left,
            Phase::Working { start, duration } | Phase::Resting { start, duration } => {
                duration.saturating_sub(now.saturating_duration_since(start))
            }
        }
    }

    pub fn tick(&mut self, now: Instant) {
        if self.remaining(now).is_zero() {
            match self.phase {
                Phase::Working { .. } => self.start_rest(now),
                Phase::Resting { .. } => self.phase = Phase::Ready,
                _ => {}
            }
        }
    }

    pub fn format_time(&self, now: Instant) -> String {
        let left = self.remaining(now);
        let secs = left.as_secs() + u64::from(left.subsec_nanos() != 0);
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    pub fn repaint_after(&self, now: Instant, background: bool) -> Option<Duration> {
        let left = self.remaining(now);
        match self.phase {
            Phase::Ready | Phase::Paused(_) => None,
            _ if background => Some(left),
            Phase::Resting { .. } => Some(Duration::from_millis(16)),
            Phase::Working { .. } => {
                // 下次显示的秒数发生变化时刷新，不累积每帧的误差。
                let nanos = left.subsec_nanos();
                Some(if nanos == 0 {
                    Duration::from_secs(1)
                } else {
                    Duration::from_nanos(nanos.into())
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_resume_keeps_fractional_progress() {
        let t = Instant::now();
        let mut timer = Timer::default();
        timer.start_work(t);
        timer.pause(t + Duration::from_millis(60_750));
        let later = t + Duration::from_secs(900);
        assert_eq!(timer.remaining(later), Duration::from_millis(1_439_250));
        timer.start_work(later);
        assert_eq!(timer.remaining(later), Duration::from_millis(1_439_250));
        timer.tick(later + Duration::from_millis(1_439_250));
        assert!(timer.is_resting());
    }

    #[test]
    fn never_displays_zero_before_the_deadline() {
        let t = Instant::now();
        let mut timer = Timer::default();
        timer.start_work(t);
        assert_eq!(timer.format_time(t + Duration::from_millis(1)), "25:00");
        assert_eq!(
            timer.format_time(t + Duration::from_millis(1_499_999)),
            "00:01"
        );
    }

    #[test]
    fn idle_does_not_poll_and_hidden_work_waits_for_deadline() {
        let t = Instant::now();
        let mut timer = Timer::default();
        assert_eq!(timer.repaint_after(t, false), None);
        timer.start_work(t);
        let now = t + Duration::from_millis(250);
        assert_eq!(
            timer.repaint_after(now, false),
            Some(Duration::from_millis(750))
        );
        assert_eq!(
            timer.repaint_after(now, true),
            Some(Duration::from_millis(1_499_750))
        );
        timer.pause(now);
        assert_eq!(timer.repaint_after(now, true), None);
    }

    #[test]
    fn late_wakeup_still_gives_a_full_break_then_waits_for_start() {
        let t = Instant::now();
        let mut timer = Timer::default();
        timer.start_work(t);
        let late = t + Duration::from_secs(1_530);
        timer.tick(late);
        assert!(timer.is_resting());
        assert_eq!(timer.format_time(late), "05:00");
        assert_eq!(
            timer.repaint_after(late, true),
            Some(Duration::from_secs(300))
        );
        timer.tick(late + Duration::from_secs(300));
        assert!(!timer.is_resting());
        assert_eq!(
            timer.repaint_after(late + Duration::from_secs(900), false),
            None
        );
        assert_eq!(timer.format_time(late + Duration::from_secs(900)), "25:00");
    }
}
