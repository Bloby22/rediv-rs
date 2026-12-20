//! Spring physics: a damped harmonic oscillator integrated with
//! semi-implicit (symplectic) Euler steps.
//!
//! Unlike a tween, a spring has no fixed duration: it chases a target
//! and settles when close enough. Retargeting mid-flight keeps the
//! current velocity, which is what makes springs feel physical for
//! gestures and layout changes. Time is injected via
//! [`SpringValue::step`]; nothing reads a clock.

/// Spring constants. Presets mirror the well-known react-spring
/// configurations (tension/friction there are stiffness/damping here).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Spring constant k. Higher = snappier.
    pub stiffness: f64,
    /// Damping coefficient c. Higher = less oscillation.
    pub damping: f64,
    /// Mass m. Higher = slower, heavier feel.
    pub mass: f64,
}

impl Default for Spring {
    fn default() -> Self {
        Self::new(170.0, 26.0, 1.0)
    }
}

impl Spring {
    pub const fn new(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            stiffness,
            damping,
            mass: if mass <= 0.0 { 1.0 } else { mass },
        }
    }

    pub const GENTLE: Self = Self::new(120.0, 14.0, 1.0);
    pub const WOBBLY: Self = Self::new(180.0, 12.0, 1.0);
    pub const STIFF: Self = Self::new(210.0, 20.0, 1.0);
    pub const SLOW: Self = Self::new(280.0, 60.0, 1.0);
    pub const MOLASSES: Self = Self::new(280.0, 120.0, 1.0);

    /// Damping ratio ζ = c / (2·√(k·m)): `< 1` oscillates,
    /// `= 1` is critically damped (fastest settle without overshoot),
    /// `> 1` crawls to the target.
    pub fn damping_ratio(&self) -> f64 {
        self.damping / (2.0 * (self.stiffness * self.mass).sqrt())
    }

    pub fn is_underdamped(&self) -> bool {
        self.damping_ratio() < 1.0
    }

    /// A spring with this configuration starting at `value`, at rest,
    /// targeting `value` (so it starts settled).
    pub fn value(&self, value: f64) -> SpringValue {
        SpringValue::new(*self, value)
    }

    /// Simulate from `from` to `to` in fixed `step_ms` increments and
    /// return the value after each step, stopping when settled or
    /// after `max_steps`. Handy for previews and tests.
    pub fn simulate(&self, from: f64, to: f64, step_ms: f64, max_steps: usize) -> Vec<f64> {
        let mut value = self.value(from);
        value.set_target(to);
        let mut values = Vec::new();
        for _ in 0..max_steps {
            let settled = value.step(step_ms);
            values.push(value.value());
            if settled {
                break;
            }
        }
        values
    }
}

/// A scalar value being pulled toward a target by a [`Spring`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringValue {
    spring: Spring,
    value: f64,
    velocity: f64,
    target: f64,
    /// Settle threshold for both distance and velocity (units/second
    /// for velocity). Default `0.001`.
    pub precision: f64,
}

impl SpringValue {
    pub fn new(spring: Spring, value: f64) -> Self {
        Self {
            spring,
            value,
            velocity: 0.0,
            target: value,
            precision: 0.001,
        }
    }

    pub fn spring(&self) -> Spring {
        self.spring
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    /// Current velocity in units per second.
    pub fn velocity(&self) -> f64 {
        self.velocity
    }

    pub fn target(&self) -> f64 {
        self.target
    }

    /// Aim at a new target, keeping current value and velocity.
    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    /// Teleport to `value` with zero velocity, targeting itself.
    pub fn jump_to(&mut self, value: f64) {
        self.value = value;
        self.velocity = 0.0;
        self.target = value;
    }

    /// Give the value an initial velocity (units per second), e.g.
    /// from a flick gesture.
    pub fn set_velocity(&mut self, velocity: f64) {
        self.velocity = velocity;
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() <= self.precision && self.velocity.abs() <= self.precision
    }

    /// Advance by `dt_ms` milliseconds. Returns `true` once settled
    /// (value snapped exactly to the target, velocity zeroed), which
    /// is the signal to stop the frame loop.
    ///
    /// Large steps are substepped at most ~4.2ms (1/240s) at a time so
    /// stiff springs stay stable even if a frame hitches; `dt_ms` is
    /// clamped to at most 1 second of simulated time per call.
    pub fn step(&mut self, dt_ms: f64) -> bool {
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return true;
        }
        let dt = (dt_ms / 1000.0).clamp(0.0, 1.0);
        if dt == 0.0 {
            return false;
        }
        let substeps = ((dt / (1.0 / 240.0)).ceil() as usize).max(1);
        let h = dt / substeps as f64;
        let Spring {
            stiffness,
            damping,
            mass,
        } = self.spring;
        for _ in 0..substeps {
            let acceleration =
                (-stiffness * (self.value - self.target) - damping * self.velocity) / mass;
            self.velocity += acceleration * h;
            self.value += self.velocity * h;
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            true
        } else {
            false
        }
    }
}
