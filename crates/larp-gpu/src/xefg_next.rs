//! Temporal metadata for Intel XeFG. Time is per rendered frame, never
//! divided by the number of generated pictures.
#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) struct Source {
    pub render: [u32; 2],
    pub output: [u32; 2],
    pub camera: bool,
}

pub(super) fn metadata(
    ms: f32,
    previous: Option<Source>,
    current: Source,
    timing: bool,
    history: bool,
) -> (f32, bool) {
    // Keep the legacy sentinel for invalid values and pauses. Do not
    // retrigger a reset every frame if a title always supplies zero.
    let valid = ms.is_finite() && ms > 0.0 && ms <= 250.0;
    let discontinuity =
        previous.is_some_and(|old| old != current) || (ms.is_finite() && ms > 250.0);
    (
        if timing && valid { ms } else { 0.0 },
        history && discontinuity,
    )
}

#[derive(Default)]
pub(super) struct Intervals {
    bins: [u32; 32],
    count: u32,
}

impl Intervals {
    // Two-ms bins to 60 ms, then 60-100 ms and overflow.
    pub fn add(&mut self, ms: f32) {
        let index = if ms > 100.0 {
            31
        } else {
            ((ms * 0.5).ceil() as usize).saturating_sub(1).min(30)
        };
        self.bins[index] += 1;
        self.count += 1;
    }

    pub fn percentile(&self, p: u32) -> String {
        let mut remaining = (self.count * p).div_ceil(100);
        if remaining == 0 {
            return "n/a".into();
        }
        for (i, &n) in self.bins.iter().enumerate() {
            if n >= remaining {
                return match i {
                    31 => ">100".into(),
                    30 => "<=100".into(),
                    _ => format!("<={}", (i + 1) * 2),
                };
            }
            remaining -= n;
        }
        "n/a".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nova_xefg_real_frame_time_and_history() {
        let a = Source {
            render: [2224, 1248],
            output: [3840, 2160],
            camera: true,
        };
        let b = Source { camera: false, ..a };
        assert_eq!(metadata(39.1, Some(a), a, true, true), (39.1, false));
        assert_eq!(metadata(39.1, Some(a), b, true, true), (39.1, true));
        assert_eq!(metadata(39.1, Some(a), b, false, false), (0.0, false));
        assert_eq!(metadata(300.0, Some(a), a, true, true), (0.0, true));
        for ms in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(metadata(ms, Some(a), a, true, true), (0.0, false));
        }
        assert!(
            metadata(
                30.0,
                Some(a),
                Source {
                    render: [1920, 1080],
                    ..a
                },
                false,
                true
            )
            .1
        );
    }

    #[test]
    fn nova_present_interval_bounds() {
        let mut h = Intervals::default();
        assert_eq!(h.percentile(95), "n/a");
        for _ in 0..95 {
            h.add(39.1);
        }
        for _ in 0..4 {
            h.add(100.0);
        }
        h.add(148.0);
        assert_eq!(h.percentile(95), "<=40");
        assert_eq!(h.percentile(99), "<=100");
        assert_eq!(h.percentile(100), ">100");
    }
}
