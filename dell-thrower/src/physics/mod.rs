use macroquad::prelude::*;

// world scale: 10 px of sim travel = 1 meter on every counter, marker post and record.
// the dell is oversized arcade furniture; the conversion is a ruler, not a physics claim.
pub const PX_PER_METER: f32 = 10.0;
pub const MILESTONE_STEP_M: f32 = 10.0;

// advance the next-milestone tracker past the current distance.
// returns the highest milestone crossed this call, if any. crossing is >= so a
// throw landing exactly on a milestone still counts it, exactly once.
pub fn crossed_milestone(distance_m: f32, next_milestone_m: &mut f32) -> Option<f32> {
    let mut crossed = None;
    while distance_m >= *next_milestone_m {
        crossed = Some(*next_milestone_m);
        *next_milestone_m += MILESTONE_STEP_M;
    }
    crossed
}

#[derive(Debug, Clone, Copy)]
pub struct PhysicsConfig {
    pub gravity: f32,
    pub air_drag: f32,
    pub bounce_damping: f32,
    pub ground_friction: f32,
    pub min_bounce_velocity: f32,
    pub max_throw_force: f32,
    pub min_throw_force: f32,
    pub charge_rate: f32,
    pub max_charge_time: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            gravity: 980.0,
            air_drag: 0.008,
            bounce_damping: 0.65,
            ground_friction: 0.92,
            min_bounce_velocity: 50.0,
            max_throw_force: 1800.0,
            min_throw_force: 300.0,
            charge_rate: 1.0,
            max_charge_time: 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ProjectileState {
    pub position: Vec2,
    pub velocity: Vec2,
    pub rotation: f32,
    pub angular_velocity: f32,
    pub mass: f32,
    pub width: f32,
    pub height: f32,
    pub bouncing: bool,
    pub bounce_count: u32,
    // forward horizontal travel in px since launch. vertical arcs and bounces
    // do not inflate it; the counter is how far the dell actually got.
    pub total_distance: f32,
    pub start_position: Vec2,
    // set when a bounce happened inside the latest update(), even if the
    // projectile already left the ground again within the same frame
    pub bounced_this_update: bool,
    pub last_ground_y: f32,
}

impl ProjectileState {
    pub fn new(
        start_pos: Vec2,
        angle: f32,
        force: f32,
        mass: f32,
        width: f32,
        height: f32,
    ) -> Self {
        let velocity = Vec2::new(angle.cos(), -angle.sin()) * force;
        let angular_velocity = (force / 200.0).clamp(-15.0, 15.0);

        Self {
            position: start_pos,
            velocity,
            rotation: angle,
            angular_velocity,
            mass,
            width,
            height,
            bouncing: false,
            bounce_count: 0,
            total_distance: 0.0,
            start_position: start_pos,
            bounced_this_update: false,
            last_ground_y: start_pos.y,
        }
    }

    pub fn update(&mut self, dt: f32, config: &PhysicsConfig, ground_y: f32) {
        // substep at a fixed 240 Hz so the same throw lands in the same place at
        // 30, 60 or 240 fps instead of wherever the frame rate feels like
        self.bounced_this_update = false;
        let steps = ((dt / (1.0 / 240.0)).ceil() as u32).clamp(1, 32);
        let h = dt / steps as f32;
        for _ in 0..steps {
            let prev_x = self.position.x;

            self.velocity.y += config.gravity * h;
            self.velocity *= 1.0 - config.air_drag * h;

            self.position += self.velocity * h;
            self.rotation += self.angular_velocity * h;

            // horizontal progress only: this telescopes to (x - start.x) regardless of
            // camera or arc height, and can never run backwards
            let dx = self.position.x - prev_x;
            if dx > 0.0 {
                self.total_distance += dx;
            }

            if self.position.y + self.height / 2.0 >= ground_y {
                self.position.y = ground_y - self.height / 2.0;

                if self.velocity.y > config.min_bounce_velocity {
                    self.velocity.y = -self.velocity.y * config.bounce_damping;
                    self.velocity.x *= config.ground_friction;
                    self.angular_velocity *= 0.8;
                    self.bounce_count += 1;
                    self.bouncing = true;
                    self.bounced_this_update = true;
                } else {
                    self.velocity.y = 0.0;
                    self.velocity.x *= config.ground_friction;
                    self.angular_velocity *= 0.95;
                    if self.velocity.x.abs() < 5.0 {
                        self.velocity.x = 0.0;
                    }
                    self.bouncing = false;
                }
            } else {
                self.bouncing = false;
            }

            if self.velocity.x.abs() < 1.0 && !self.bouncing {
                self.velocity.x = 0.0;
            }
        }
    }

    pub fn distance_metres(&self) -> f32 {
        self.total_distance / PX_PER_METER
    }

    pub fn is_moving(&self) -> bool {
        self.velocity.length() > 1.0
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(
            self.position.x - self.width / 2.0,
            self.position.y - self.height / 2.0,
            self.width,
            self.height,
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThrowResult {
    pub distance: f32,
    pub score: u64,
    pub bounces: u32,
    pub max_height: f32,
    pub critical: bool,
    pub perfect: bool,
    pub combo_multiplier: f32,
}

pub fn calculate_throw_result(
    state: &ProjectileState,
    _config: &PhysicsConfig,
    charge_ratio: f32,
) -> ThrowResult {
    let distance = state.total_distance;
    let base_score = (distance / 10.0) as u64;
    let bounce_bonus = state.bounce_count as u64 * 50;
    let height_bonus = (state.last_ground_y - (state.position.y - state.velocity.y.abs() * 0.5))
        .max(0.0) as u64
        / 5;

    let critical = charge_ratio > 0.95 && rand::gen_range(0.0, 1.0) < 0.15;
    let perfect = charge_ratio > 0.98 && state.bounce_count >= 3;

    let mut multiplier = 1.0 + charge_ratio * 0.5;
    if critical {
        multiplier *= 2.0;
    }
    if perfect {
        multiplier *= 1.5;
    }

    let score = ((base_score + bounce_bonus + height_bonus) as f32 * multiplier) as u64;

    ThrowResult {
        distance,
        score,
        bounces: state.bounce_count,
        max_height: state.last_ground_y
            - (state.position.y - state.velocity.y.abs() * 0.5).min(state.last_ground_y),
        critical,
        perfect,
        combo_multiplier: multiplier,
    }
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub position: Vec2,
    pub velocity: Vec2,
    pub color: Color,
    pub size: f32,
    pub life: f32,
    pub max_life: f32,
    pub particle_type: ParticleType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleType {
    Spark,
    Smoke,
    Debris,
    Impact,
    Bolt,
}

impl Particle {
    pub fn new(
        position: Vec2,
        velocity: Vec2,
        color: Color,
        size: f32,
        life: f32,
        particle_type: ParticleType,
    ) -> Self {
        Self {
            position,
            velocity,
            color,
            size,
            life,
            max_life: life,
            particle_type,
        }
    }

    pub fn update(&mut self, dt: f32, gravity: f32) {
        self.velocity.y += gravity * dt * 0.3;
        self.velocity *= 0.98;
        self.position += self.velocity * dt;
        self.life -= dt;
        self.size *= 0.99;
    }

    pub fn is_alive(&self) -> bool {
        self.life > 0.0
    }

    pub fn alpha(&self) -> f32 {
        (self.life / self.max_life).clamp(0.0, 1.0)
    }

    pub fn draw(&self) {
        let alpha = self.alpha();
        let color = Color::new(
            self.color.r,
            self.color.g,
            self.color.b,
            self.color.a * alpha,
        );

        match self.particle_type {
            ParticleType::Spark => {
                draw_circle(self.position.x, self.position.y, self.size, color);
            }
            ParticleType::Smoke => {
                draw_circle(self.position.x, self.position.y, self.size * 2.0, color);
            }
            ParticleType::Debris => {
                draw_rectangle(
                    self.position.x - self.size / 2.0,
                    self.position.y - self.size / 2.0,
                    self.size,
                    self.size,
                    color,
                );
            }
            ParticleType::Impact => {
                draw_circle_lines(self.position.x, self.position.y, self.size, 2.0, color);
            }
            ParticleType::Bolt => {
                draw_line(
                    self.position.x,
                    self.position.y,
                    self.position.x + self.velocity.x * 0.1,
                    self.position.y + self.velocity.y * 0.1,
                    2.0,
                    color,
                );
            }
        }
    }
}

pub fn spawn_impact_particles(
    position: Vec2,
    velocity: Vec2,
    color: Color,
    count: u32,
) -> Vec<Particle> {
    let mut particles = Vec::new();
    for _ in 0..count {
        let angle = rand::gen_range(0.0, std::f32::consts::TAU);
        let speed = rand::gen_range(50.0, 300.0);
        let particle_velocity = Vec2::new(angle.cos(), angle.sin()) * speed + velocity * 0.3;
        let size = rand::gen_range(2.0, 6.0);
        let life = rand::gen_range(0.3, 1.0);

        let p_type = match rand::gen_range(0, 3) {
            0 => ParticleType::Spark,
            1 => ParticleType::Debris,
            _ => ParticleType::Smoke,
        };

        particles.push(Particle::new(
            position,
            particle_velocity,
            color,
            size,
            life,
            p_type,
        ));
    }
    particles
}

pub fn spawn_bolt_particles(position: Vec2, count: u32, color: Color) -> Vec<Particle> {
    let mut particles = Vec::new();
    for _ in 0..count {
        let angle = rand::gen_range(0.0, std::f32::consts::TAU);
        let speed = rand::gen_range(100.0, 400.0);
        let velocity = Vec2::new(angle.cos(), angle.sin()) * speed;
        let size = rand::gen_range(3.0, 8.0);
        let life = rand::gen_range(0.5, 1.5);
        particles.push(Particle::new(
            position,
            velocity,
            color,
            size,
            life,
            ParticleType::Bolt,
        ));
    }
    particles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projectile_falls_and_bounces_on_ground() {
        let config = PhysicsConfig::default();
        let mut p = ProjectileState::new(Vec2::new(0.0, 100.0), -1.2, 0.0, 1.0, 40.0, 30.0);
        p.velocity = Vec2::new(120.0, 0.0);
        let ground_y = 500.0;

        for _ in 0..120 {
            p.update(1.0 / 60.0, &config, ground_y);
            if p.bounced_this_update {
                break;
            }
        }
        assert!(p.bounce_count > 0, "projectile should bounce on the ground");
        assert!(p.position.y <= ground_y);
        assert!(p.total_distance > 0.0);
    }

    #[test]
    fn throw_result_scales_with_distance() {
        let config = PhysicsConfig::default();
        let near = ProjectileState {
            total_distance: 100.0,
            bounce_count: 0,
            ..ProjectileState::new(Vec2::new(0.0, 400.0), -0.7, 10.0, 1.0, 40.0, 30.0)
        };
        let far = ProjectileState {
            total_distance: 1000.0,
            bounce_count: 2,
            ..near.clone()
        };
        let r_near = calculate_throw_result(&near, &config, 0.5);
        let r_far = calculate_throw_result(&far, &config, 0.5);
        assert!(r_far.score > r_near.score);
        assert!(!r_near.critical && !r_near.perfect); // mid charge: deterministic
    }

    #[test]
    fn distance_is_horizontal_not_arc_length() {
        let config = PhysicsConfig::default();
        // straight up lob: lots of travel, almost no distance
        let mut up = ProjectileState::new(Vec2::new(200.0, 400.0), -1.55, 1200.0, 1.0, 40.0, 30.0);
        for _ in 0..240 {
            up.update(1.0 / 60.0, &config, 500.0);
        }
        assert!(
            up.distance_metres() < 15.0,
            "vertical lob counted {} m",
            up.distance_metres()
        );
        // flat throw: distance matches final displacement from launch
        let mut flat =
            ProjectileState::new(Vec2::new(200.0, 400.0), -0.35, 1400.0, 1.0, 40.0, 30.0);
        for _ in 0..600 {
            flat.update(1.0 / 60.0, &config, 500.0);
            if !flat.is_moving() && !flat.bouncing {
                break;
            }
        }
        let displacement_m = (flat.position.x - flat.start_position.x) / PX_PER_METER;
        assert!(
            (flat.distance_metres() - displacement_m).abs() < 0.5,
            "counter {} vs displacement {}",
            flat.distance_metres(),
            displacement_m
        );
        assert!(flat.distance_metres() > 30.0);
    }

    #[test]
    fn distance_is_frame_rate_independent() {
        let config = PhysicsConfig::default();
        let run = |dt: f32| {
            let mut p = ProjectileState::new(Vec2::new(0.0, 400.0), -0.7, 1500.0, 1.0, 40.0, 30.0);
            let steps = (6.0 / dt) as usize;
            for _ in 0..steps {
                p.update(dt, &config, 500.0);
                if !p.is_moving() && !p.bouncing {
                    break;
                }
            }
            p.distance_metres()
        };
        let coarse = run(1.0 / 30.0);
        let fine = run(1.0 / 240.0);
        assert!(
            (coarse - fine).abs() < 3.0,
            "30fps {coarse} m vs 240fps {fine} m"
        );
    }

    #[test]
    fn milestones_cross_once_in_order() {
        let mut next = MILESTONE_STEP_M;
        assert_eq!(crossed_milestone(9.9, &mut next), None);
        assert_eq!(crossed_milestone(10.0, &mut next), Some(10.0));
        assert_eq!(
            crossed_milestone(10.0, &mut next),
            None,
            "no refire hovering"
        );
        assert_eq!(crossed_milestone(25.0, &mut next), Some(20.0));
        assert_eq!(next, 30.0);
    }

    #[test]
    fn impact_particles_spawn() {
        let parts = spawn_impact_particles(
            Vec2::new(10.0, 20.0),
            Vec2::new(5.0, -5.0),
            Color::new(1.0, 1.0, 1.0, 1.0),
            8,
        );
        assert_eq!(parts.len(), 8);
    }
}
