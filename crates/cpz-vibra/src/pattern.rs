//! The envelope shapes: each gives an amplitude from 0 to 1 over one period.

#[derive(Clone, Copy)]
pub struct Mode {
    pub name: &'static str,
    pub period: f32,
    shape: fn(f32) -> f32,
}

impl Mode {
    /// Output amplitude at phase `u` in 0..1 of one period.
    pub fn amp(&self, u: f32) -> f32 {
        (self.shape)(u.rem_euclid(1.0)).clamp(0.0, 1.0)
    }
}

pub const MODES: [Mode; 10] = [
    Mode {
        name: "Steady",
        period: 1.0,
        shape: steady,
    },
    Mode {
        name: "Pulse",
        period: 1.6,
        shape: pulse,
    },
    Mode {
        name: "Throb",
        period: 0.42,
        shape: throb,
    },
    Mode {
        name: "Wave",
        period: 2.8,
        shape: wave,
    },
    Mode {
        name: "Ramp",
        period: 3.4,
        shape: ramp,
    },
    Mode {
        name: "Heartbeat",
        period: 1.2,
        shape: heartbeat,
    },
    Mode {
        name: "Tease",
        period: 4.2,
        shape: tease,
    },
    Mode {
        name: "Climb",
        period: 3.2,
        shape: climb,
    },
    Mode {
        name: "Storm",
        period: 3.84,
        shape: storm,
    },
    Mode {
        name: "Quake",
        period: 2.4,
        shape: quake,
    },
];

pub fn mode_index(name: &str) -> Option<usize> {
    MODES.iter().position(|m| m.name == name)
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A trapezoid on the period: off, up over `edge`, on, down over `edge`.
fn window(u: f32, start: f32, end: f32, edge: f32) -> f32 {
    if u <= start || u >= end {
        return 0.0;
    }
    let edge = edge.min((end - start) * 0.5).max(0.0001);
    ease((u - start) / edge).min(ease((end - u) / edge))
}

fn steady(_: f32) -> f32 {
    1.0
}

fn pulse(u: f32) -> f32 {
    window(u, 0.04, 0.56, 0.12)
}

fn throb(u: f32) -> f32 {
    window(u, 0.08, 0.58, 0.12)
}

fn wave(u: f32) -> f32 {
    ease(0.5 - 0.5 * (std::f32::consts::TAU * u).cos())
}

fn ramp(u: f32) -> f32 {
    if u < 0.78 {
        ease(u / 0.78)
    } else {
        1.0 - ease((u - 0.78) / 0.22)
    }
}

fn heartbeat(u: f32) -> f32 {
    (window(u, 0.04, 0.18, 0.05) + 0.75 * window(u, 0.27, 0.40, 0.045)).min(1.0)
}

fn tease(u: f32) -> f32 {
    (window(u, 0.74, 0.80, 0.02)
        + 0.8 * window(u, 0.84, 0.88, 0.018)
        + 0.65 * window(u, 0.91, 0.96, 0.022))
    .min(1.0)
}

fn climb(u: f32) -> f32 {
    let steps = 8.0;
    let at = u * steps;
    let i = at.floor().min(steps - 1.0) as usize;
    let f = at - at.floor();
    ((i + 1) as f32 / steps) * window(f, 0.10, 0.62, 0.18)
}

const STORM: [f32; 32] = [
    0.8, 0.0, 0.5, 1.0, 0.0, 0.0, 0.7, 0.3, 0.0, 0.9, 0.0, 0.4, 1.0, 0.0, 0.6, 0.0, 0.2, 0.0, 0.8,
    0.0, 0.0, 0.9, 0.6, 0.0, 0.4, 1.0, 0.0, 0.3, 0.0, 0.7, 0.0, 0.5,
];

fn storm(u: f32) -> f32 {
    let at = u * STORM.len() as f32;
    let i = at.floor().min((STORM.len() - 1) as f32) as usize;
    let f = at - at.floor();
    STORM[i] * window(f, 0.10, 0.90, 0.25)
}

fn quake(u: f32) -> f32 {
    let env = window(u, 0.06, 0.78, 0.14);
    let tremble = 0.70 + 0.30 * (0.5 - 0.5 * (std::f32::consts::TAU * 6.0 * u).cos());
    env * tremble
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_stays_in_range_and_returns_to_its_start() {
        for m in &MODES {
            for i in 0..1000 {
                let u = i as f32 / 1000.0;
                let a = m.amp(u);
                assert!((0.0..=1.0).contains(&a), "{} at {u}: {a}", m.name);
                let next = m.amp((u + 0.001).rem_euclid(1.0));
                assert!(
                    (a - next).abs() < 0.25,
                    "{} jumps at {u}: {a} to {next}",
                    m.name
                );
            }
            let a = m.amp(0.999);
            let b = m.amp(0.0);
            assert!((a - b).abs() < 0.1, "{} seam {a} to {b}", m.name);
        }
    }

    #[test]
    fn patterns_are_distinct() {
        let sample = |m: &Mode| -> Vec<i32> {
            (0..200)
                .map(|i| (m.amp(i as f32 / 200.0) * 100.0) as i32)
                .collect()
        };
        for (i, a) in MODES.iter().enumerate() {
            for b in MODES.iter().skip(i + 1) {
                assert_ne!(sample(a), sample(b), "{} and {}", a.name, b.name);
            }
        }
    }
}
