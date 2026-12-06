//! Tests only: a stand-in for Delirium's body (`crate::delirium_np::DlBody`), so the integration
//! (its frames, the put-on, the hand-overs and retakes, the joint limits held, the ground fed, the
//! rise's sequencing) runs in CI, where Delirium cannot (it needs the player's GTA IV). It is a
//! mechanical double, nothing of Delirium's: standing, it takes a hit as a small shove and stands,
//! a heavy one told little health is left (or its death) as a fall, tipping over its feet onto the
//! ground in under a second; walls given in the world mesh push its parts out of their faces;
//! lying, it settles flat on the ground the world mesh gives it; its muscles on (`rise`/`follow`), its
//! parts go to the pose given, quickly; its parts set as asked. Metres from the origin,
//! Z up, 21 parts as Delirium's.

use crate::delirium_np::DlBody;
use delirium_bridge::agent::PartState;
use delirium_bridge::delirium::prelude::{Quat, Transform, Vec3};
use delirium_bridge::rig::Rig;
use std::cell::Cell;
use std::sync::OnceLock;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static SINK: Cell<f32> = const { Cell::new(0.0) };
}

/// Lying (limp or rising), the stand-in's parts rest this far (m) into the ground under them, as
/// Delirium's body sank into the rocks of Patrick's 10:23 clip (the pelvis 12 to 18 units under):
/// 0 on every other test.
pub fn set_sink(m: f32) {
    SINK.with(|s| s.set(m));
}

/// Bodies go to the stand-in on this thread (as if Delirium ran).
pub fn set_on(on: bool) {
    ON.with(|o| o.set(on));
}

pub fn on() -> bool {
    ON.with(|o| o.get())
}

/// The stand-in's rig: each of Delirium's parts on its FNV bone as the bind pose has it.
pub fn rig() -> &'static Rig {
    static R: OnceLock<Rig> = OnceLock::new();
    R.get_or_init(|| {
        let s = crate::delirium_np::skel();
        let names: Vec<&str> = s.names.iter().map(String::as_str).collect();
        let bones = delirium_bridge::rig::part_bones(&names);
        let parts: Vec<Transform> = (0..21)
            .map(|p| s.rest[bones[p].or(bones[7]).unwrap()])
            .collect();
        Rig::new(&names, &s.parents, &s.rest, &parts).unwrap()
    })
}

/// A stand-in body at `states`.
pub fn body(states: &[PartState]) -> Box<dyn DlBody> {
    Box::new(StandIn {
        parts: states.iter().map(|s| s.frame).collect(),
        vel: states.iter().map(|s| s.velocity).collect(),
        state: State::Standing,
        dead: false,
        follow: Vec::new(),
        rise: false,
        still: 0.0,
        triangles: Vec::new(),
        walls: Vec::new(),
        limp_for: 0.0,
        shrug: 0.0,
        shrug_for: 0.0,
    })
}

/// A hit's force over which it falls (Delirium's shot force for a hit past the knockdown
/// threshold: `crate::delirium_np::shot_force`), told less than this share of its health is left:
/// with more, Delirium's shot task staggers and stands (Patrick's PC run on fcb591c: every 160 N s
/// hit given full health stood again within 2 s, and the knockdowns never went down).
const FALL_FORCE: f32 = 600.0;
const FALL_HEALTH: f32 = 0.5;
/// Its fall's length (s), its muscles' quickness (each second they close this share of the way,
/// as an exponent), a shove's speed per unit of force (m/s), its parts' radius over the ground (m).
const FALL_FOR: f32 = 0.8;
const MUSCLE: f32 = 9.0;
const SHOVE: f32 = 0.0015;
const RADIUS: f32 = 0.06;
/// How far behind a wall's face a part is still pushed out of it (m).
const WALL_DEPTH: f32 = 0.4;
/// How fast a limp body comes down onto the ground under it (m/s).
const SETTLE: f32 = 1.5;
/// A surface this far over a part (m) still counts as its ground (a part sunk a little into it).
const UNDER_TOLERANCE: f32 = 0.15;

enum State {
    Standing,
    /// Tipping over its feet: seconds in, the axis, the pivot, the pose it started from.
    Falling(f32, Vec3, Vec3, Vec<Transform>),
    Lying,
}

struct StandIn {
    parts: Vec<Transform>,
    vel: Vec<Vec3>,
    state: State,
    dead: bool,
    follow: Vec<Transform>,
    rise: bool,
    still: f32,
    /// The ground's triangles facing up (the world mesh).
    triangles: Vec<[Vec3; 3]>,
    /// The walls' triangles (facing across) and each one's front.
    walls: Vec<([Vec3; 3], Vec3)>,
    /// How long it has lain limp (s): its arms swing meanwhile.
    limp_for: f32,
    /// A hit's shrug standing (rad, at its height), and how long it has gone on (s).
    shrug: f32,
    shrug_for: f32,
}

/// Hit standing, its shoulders shrug: each arm turned about its clavicle this far (rad), dying out
/// over [`SHRUG_FOR`] (s), its shoulder off where FNV's skeleton has it, as Delirium's staggers do
/// (Patrick's PC run on 5f52c0e: the upper arms drawn 4 to 6 units off their bones, 0.5 to 1.8 s
/// after a light hit).
const SHRUG: f32 = 0.5;
const SHRUG_FOR: f32 = 1.2;

/// Lying limp, each arm (its clavicle, upper arm, forearm and hand: parts 13 to 16, 17 to 20)
/// swings about its clavicle as Delirium's arms do on the ground, this far (rad) at this rate
/// (rad/s): past FNV's own joint limits (Patrick's PC run on 5f52c0e: an upper arm 85 degrees out
/// of them), the shoulder moved off where FNV's skeleton has it.
const ARM_SWING: f32 = 1.4;
const ARM_RATE: f32 = 2.5;

impl StandIn {
    /// The ground's height under `p`: the highest triangle facing up there at or below it (a
    /// rail's bar over a part lying under it is not its ground), else the lowest over it (a part
    /// sunk under the floor is brought back onto it).
    fn ground(&self, p: Vec3) -> Option<f32> {
        let mut below: Option<f32> = None;
        let mut above: Option<f32> = None;
        for [a, b, c] in &self.triangles {
            let (v0, v1, v2) = (*b - *a, *c - *a, p - *a);
            let d = v0.x * v1.y - v1.x * v0.y;
            if d.abs() < 1e-9 {
                continue;
            }
            let u = (v2.x * v1.y - v1.x * v2.y) / d;
            let v = (v0.x * v2.y - v2.x * v0.y) / d;
            if u >= -1e-4 && v >= -1e-4 && u + v <= 1.0 + 1e-4 {
                let z = a.z + u * v0.z + v * v1.z;
                if z <= p.z + UNDER_TOLERANCE {
                    below = Some(below.map_or(z, |h: f32| h.max(z)));
                } else {
                    above = Some(above.map_or(z, |h: f32| h.min(z)));
                }
            }
        }
        below.or(above)
    }

    /// The whole pose lifted so no part is under the ground; lying limp (no muscles on it), let
    /// down onto it as well (at most [`SETTLE`] m/s), so it lies on the ground, never propped
    /// over it.
    fn onto_ground(&mut self, dt: f32) {
        let sink = if matches!(self.state, State::Lying) {
            SINK.with(Cell::get)
        } else {
            0.0
        };
        let lift = self
            .parts
            .iter()
            .filter_map(|p| {
                self.ground(p.translation)
                    .map(|g| g + RADIUS - sink - p.translation.z)
            })
            .reduce(f32::max)
            .unwrap_or(0.0);
        let limp = matches!(self.state, State::Lying) && (self.dead || self.follow.is_empty());
        if lift < 0.0 && limp {
            let down = lift.max(-SETTLE * dt);
            for p in &mut self.parts {
                p.translation.z += down;
            }
        }
        if lift > 0.0 {
            for p in &mut self.parts {
                p.translation.z += lift;
            }
            for v in &mut self.vel {
                v.z = v.z.max(0.0);
            }
        }
    }

    /// Whether a part is within a wall's face (as [`StandIn::out_of_walls`] would push it out).
    fn in_a_wall(&self) -> bool {
        self.parts.iter().any(|p| {
            self.walls.iter().any(|([a, b, c], n)| {
                let d = (p.translation - *a).dot(*n);
                if d >= RADIUS || d <= -WALL_DEPTH {
                    return false;
                }
                let q = p.translation - *n * d;
                let (v0, v1, v2) = (*b - *a, *c - *a, q - *a);
                let (d00, d01, d11) = (v0.dot(v0), v0.dot(v1), v1.dot(v1));
                let (d20, d21) = (v2.dot(v0), v2.dot(v1));
                let den = d00 * d11 - d01 * d01;
                if den.abs() < 1e-12 {
                    return false;
                }
                let v = (d11 * d20 - d01 * d21) / den;
                let w = (d00 * d21 - d01 * d20) / den;
                v >= 0.0 && w >= 0.0 && v + w <= 1.0
            })
        })
    }

    /// Each part within a wall's face (from [`WALL_DEPTH`] behind it to its radius in front) put
    /// back out in front of it, as a collider pushes a body out of a face it is in.
    fn out_of_walls(&mut self) {
        for p in &mut self.parts {
            for ([a, b, c], n) in &self.walls {
                let d = (p.translation - *a).dot(*n);
                if d >= RADIUS || d <= -WALL_DEPTH {
                    continue;
                }
                let q = p.translation - *n * d;
                let (v0, v1, v2) = (*b - *a, *c - *a, q - *a);
                let (d00, d01, d11) = (v0.dot(v0), v0.dot(v1), v1.dot(v1));
                let (d20, d21) = (v2.dot(v0), v2.dot(v1));
                let den = d00 * d11 - d01 * d01;
                if den.abs() < 1e-12 {
                    continue;
                }
                let v = (d11 * d20 - d01 * d21) / den;
                let w = (d00 * d21 - d01 * d20) / den;
                if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
                    p.translation += *n * (RADIUS - d);
                }
            }
        }
    }

    /// It begins to fall along `dir` (flat), over its feet.
    fn fall(&mut self, dir: Vec3) {
        if !matches!(self.state, State::Standing) {
            return;
        }
        let flat = Vec3::new(dir.x, dir.y, 0.0).normalize_or(Vec3::X);
        let feet = (self.parts[3].translation + self.parts[6].translation) * 0.5;
        let axis = Vec3::Z.cross(flat).normalize_or(Vec3::Y);
        self.state = State::Falling(0.0, axis, feet, self.parts.clone());
        self.follow.clear();
        self.rise = false;
    }
}

impl DlBody for StandIn {
    fn set_mesh(&mut self, mesh: &delirium_bridge::world::Mesh) -> Result<(), String> {
        let v = |i: u32| Vec3::from_array(mesh.positions[i as usize]);
        self.triangles = mesh
            .triangles
            .iter()
            .map(|t| [v(t[0]), v(t[1]), v(t[2])])
            .filter(|[a, b, c]| (*b - *a).cross(*c - *a).normalize_or_zero().z > 0.5)
            .collect();
        self.walls = mesh
            .triangles
            .iter()
            .map(|t| [v(t[0]), v(t[1]), v(t[2])])
            .filter_map(|[a, b, c]| {
                let n = (b - a).cross(c - a).normalize_or_zero();
                (n != Vec3::ZERO && n.z.abs() < 0.5).then_some(([a, b, c], n))
            })
            .collect();
        Ok(())
    }
    fn shot(
        &mut self,
        part: usize,
        _at: Vec3,
        dir: Vec3,
        health: f32,
        force: f32,
    ) -> Result<(), String> {
        if matches!(self.state, State::Standing)
            && !self.dead
            && force > FALL_FORCE
            && health < FALL_HEALTH
        {
            self.fall(dir);
        } else {
            let k = part.min(self.vel.len().saturating_sub(1));
            let push = dir * (force * SHOVE);
            if matches!(self.state, State::Standing) {
                for v in &mut self.vel {
                    *v += push * 0.5;
                }
                self.shrug = SHRUG;
                self.shrug_for = 0.0;
            } else {
                self.vel[k] += push;
            }
        }
        Ok(())
    }
    fn blast(&mut self, at: Vec3, _radius: f32, _speed: f32) -> Result<(), String> {
        let from = self.parts[0].translation - at;
        self.fall(from);
        Ok(())
    }
    fn kill(&mut self) -> Result<(), String> {
        self.dead = true;
        self.follow.clear();
        self.rise = false;
        let back = self.parts[0].rotation * Vec3::Y;
        self.fall(-back);
        Ok(())
    }
    fn step(&mut self, dt: f32) -> Result<(), String> {
        let mut done_falling = false;
        // Tipping over, it stops where a part meets a wall's face (a rail's bar, a wall): it lies
        // against it from there, as a body falling onto it does (tipped on through it, the CI's
        // rail threw its parts back out of the bar at hundreds of kN).
        let was = matches!(self.state, State::Falling(..)).then(|| self.parts.clone());
        match &mut self.state {
            State::Falling(t, axis, pivot, start) => {
                *t += dt;
                let a = (*t / FALL_FOR).min(1.0) * std::f32::consts::FRAC_PI_2;
                let q = Quat::from_axis_angle(*axis, a);
                for (p, s) in self.parts.iter_mut().zip(start.iter()) {
                    p.translation = *pivot + q * (s.translation - *pivot);
                    p.rotation = (q * s.rotation).normalize();
                }
                done_falling = *t >= FALL_FOR;
            }
            State::Standing | State::Lying => {
                let decay = (-6.0 * dt).exp();
                for (p, v) in self.parts.iter_mut().zip(self.vel.iter_mut()) {
                    p.translation += *v * dt;
                    *v *= decay;
                }
                if !self.dead && !self.follow.is_empty() && self.follow.len() == self.parts.len() {
                    let k = 1.0 - (-(if self.rise { MUSCLE } else { MUSCLE * 0.4 }) * dt).exp();
                    for (p, f) in self.parts.iter_mut().zip(&self.follow) {
                        p.translation = p.translation.lerp(f.translation, k);
                        p.rotation = p.rotation.slerp(f.rotation, k).normalize();
                    }
                    self.still = 0.0;
                } else if matches!(self.state, State::Lying) {
                    self.still += dt;
                }
            }
        }
        if let Some(was) = was {
            if self.in_a_wall() {
                self.parts = was;
                done_falling = true;
            }
        }
        if done_falling {
            self.state = State::Lying;
            self.still = 0.0;
            self.vel.fill(Vec3::ZERO);
        }
        // A hit's shrug standing: both arms turned up about their clavicles, dying out.
        if self.shrug > 0.0 && self.parts.len() == 21 {
            let at = |t: f32| self.shrug * (std::f32::consts::PI * (t / SHRUG_FOR).min(1.0)).sin();
            let before = at(self.shrug_for);
            self.shrug_for += dt;
            let turn = at(self.shrug_for) - before;
            let forward = self.parts[10].rotation * Vec3::Y;
            for (arm, sign) in [(13usize, 1.0f32), (17, -1.0)] {
                let q = Quat::from_axis_angle(forward, sign * turn);
                let pivot = self.parts[arm].translation;
                for k in arm..arm + 4 {
                    let p = &mut self.parts[k];
                    p.translation = pivot + q * (p.translation - pivot);
                    p.rotation = (q * p.rotation).normalize();
                }
            }
            if self.shrug_for >= SHRUG_FOR {
                self.shrug = 0.0;
            }
        }
        // Its arms swing while it lies limp, each about its clavicle, the two out of step.
        let limp = matches!(self.state, State::Lying) && (self.dead || self.follow.is_empty());
        if limp && self.parts.len() == 21 {
            let before = ARM_SWING * (ARM_RATE * self.limp_for).sin();
            self.limp_for += dt;
            let now = ARM_SWING * (ARM_RATE * self.limp_for).sin();
            let across = self.parts[10].rotation * Vec3::X;
            for (arm, sign) in [(13usize, 1.0f32), (17, -1.0)] {
                let q = Quat::from_axis_angle(across, sign * (now - before));
                let pivot = self.parts[arm].translation;
                for k in arm..arm + 4 {
                    let p = &mut self.parts[k];
                    p.translation = pivot + q * (p.translation - pivot);
                    p.rotation = (q * p.rotation).normalize();
                }
            }
        } else {
            self.limp_for = 0.0;
        }
        // Up again on its feet (its muscles brought it there): standing.
        if matches!(self.state, State::Lying) && !self.dead && self.rise {
            let up = self.parts[12].translation - self.parts[0].translation;
            if up.normalize_or_zero().z > 0.95 {
                self.state = State::Standing;
            }
        }
        self.onto_ground(dt);
        self.out_of_walls();
        Ok(())
    }
    fn parts(&self) -> Result<Vec<Transform>, String> {
        Ok(self.parts.clone())
    }
    fn balancing(&self) -> bool {
        matches!(self.state, State::Standing) && !self.dead && self.follow.is_empty()
    }
    fn should_get_up(&self, after: f32) -> bool {
        matches!(self.state, State::Lying) && !self.dead && self.still >= after
    }
    fn relax(&mut self) -> Result<(), String> {
        self.follow.clear();
        self.rise = false;
        // Relaxed on its feet: it goes down the way it is moving (else backward).
        if matches!(self.state, State::Standing) {
            let v = self.vel.first().copied().unwrap_or(Vec3::ZERO);
            let back = -(self.parts[0].rotation * Vec3::Y);
            self.fall(if v.length() > 0.05 { v } else { back });
        }
        Ok(())
    }
    fn kick(&mut self, dv: Vec3) -> Result<(), String> {
        // Tipping over its feet, its fall is its own (the kick is in the fall's way already).
        if !matches!(self.state, State::Falling(..)) {
            for v in &mut self.vel {
                *v += dv;
            }
        }
        Ok(())
    }
    fn rise(&mut self, on: bool, _help: f32) -> Result<(), String> {
        self.rise = on;
        Ok(())
    }
    fn follow(&mut self, parts: &[Transform]) -> Result<(), String> {
        self.follow = parts.to_vec();
        Ok(())
    }
    fn set_part(&mut self, part: usize, state: &PartState) -> Result<(), String> {
        if let (Some(p), Some(v)) = (self.parts.get_mut(part), self.vel.get_mut(part)) {
            *p = state.frame;
            *v = state.velocity;
        }
        Ok(())
    }
}
