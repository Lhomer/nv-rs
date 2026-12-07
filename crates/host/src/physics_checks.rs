//! The hit reactions' checks, the same in the game's self-test on the player's PC
//! (`crate::physics_selftest`, with Delirium) and in the CI's replay over the stand-in body
//! (`crate::delirium_stand_in`): each frame an actor's body is watched ([`Frame`]), then
//! [`judge`] says each check's PASS or FAIL with its figures. A check marked [`Where::Pc`] is about
//! what Delirium's own body does (it stays up, it rises): over the stand-in it only shows the
//! integration's sequencing lets it, so it counts only on the player's PC.

use ragdoll_core::flinch::{length, sub, M3, V3};
use ragdoll_core::np_body::UNITS;

/// One frame of an actor watched.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Seconds since the scenario began, and this frame's seconds.
    pub t: f32,
    pub dt: f32,
    /// The bodies drawn (each body's node's world, game units); empty: New Physics has let go.
    pub drawn: Vec<(M3, V3)>,
    /// The floor under the actor (game units).
    pub floor: f32,
    /// The ground under each body drawn (game units, `drawn`'s order); empty: `floor` for all.
    pub ground: Vec<f32>,
    /// A hit's impulse this frame (N s; 0: none).
    pub hit: f32,
    /// New Physics' rise under way (downed, its rise asked for).
    pub rising: bool,
    /// New Physics has it downed (its downed controller: lying, settling, rising).
    pub down: bool,
    /// The world's collision crosses the torso (a cast from the pelvis to the head meets it): a
    /// body risen with a rail's bar through it (Patrick's 18:52 clip).
    pub through: bool,
    /// Who has the body (`crate::new_physics::Watch::owner`; `animation` once let go).
    pub owner: &'static str,
    /// Waiting for, or handed to, the game's ragdoll.
    pub havok: bool,
    /// The open hit's most against a wall (N) and on the floor (body weights).
    pub wall: f32,
    pub floor_load: f32,
    /// The open hit's most on the hands and forearms, downed (N).
    pub hands: f32,
    /// The game has the actor dead.
    pub dead: bool,
    /// The bodies on screen (each body's node's world, game units): `drawn` while New Physics has
    /// it, the game's animation once let go; empty: not read.
    pub shown: Vec<(M3, V3)>,
    /// The actor's reference (game units).
    pub root: V3,
}

/// What a scenario expects of the body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Expect {
    /// A light hit: it stays on its feet.
    pub stays_standing: bool,
    /// It goes down and must stand again.
    pub rises: bool,
    /// It dies: its corpse Delirium's.
    pub dies: bool,
    /// Its standing pelvis height over the floor (game units).
    pub standing: f32,
}

/// Where a check counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    /// Everywhere: the integration's own (frames, hand-overs, limits, the ground).
    Both,
    /// Only with real Delirium (the player's PC): what its body does.
    Pc,
}

/// One check's verdict.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub name: &'static str,
    pub pass: bool,
    pub detail: String,
    pub counts: Where,
}

/// The limits (Patrick's 17:47 asks).
pub const STANDING_LOW: f32 = 0.85;
pub const UPRIGHT_LEAN: f32 = 15.0;
pub const UPRIGHT_PELVIS: f32 = 0.9;
/// The settle and the get-up's budget after it goes down (s): 3 s to settle, up to 5 s to rise,
/// and a second for the fall itself.
pub const RISE_BUDGET: f32 = 9.0;
/// At the end of the rise (a second either side of upright) no bone moves more in a frame (game
/// units).
pub const SNAP_MOST: f32 = 10.0;
/// No bone ever moves faster than this (m/s), nor more than [`JUMP_MOST`] in a frame.
pub const SPEED_MOST: f32 = 9.0;
pub const JUMP_MOST: f32 = 15.0;
/// The pelvis never goes up faster than this (m/s) over [`UP_WINDOW`] (s): New Physics' own rise
/// at most about 1.7 m/s (the stand-in's), a body bounced off a 37-degree bump in its fall 2.0, a
/// body stood up from a crouch in a fifth of a second near 3.
pub const UP_MOST: f32 = 2.5;
pub const UP_WINDOW: f32 = 0.1;

/// The most a bone may move in a frame `dt` s long (game units): [`JUMP_MOST`], or in a long
/// frame what [`SPEED_MOST`] covers in it.
pub fn jump_allowed(dt: f32) -> f32 {
    JUMP_MOST.max(SPEED_MOST * UNITS * dt)
}
/// The pelvis never more than this over its standing height (game units): a launch.
pub const OVER_STANDING: f32 = 25.0;
/// A hit under this impulse (N s) is a light one (a 9mm's 25.9): it never downs the body (it
/// goes down within [`LIGHT_DOWN_WITHIN`] of one with no heavier hit since).
pub const LIGHT_HIT: f32 = 100.0;
pub const LIGHT_DOWN_WITHIN: f32 = 3.0;
/// Down again with no hit in this long before (s): a fall of its own (Patrick's 23:16 log, "down
/// again" at least 8 times).
pub const DOWN_AGAIN_HIT: f32 = 1.5;
/// A bone's distance from its parent's never further from its length than this share, nor this
/// many units (a stretched limb).
pub const STRETCH_SHARE: f32 = 0.12;
pub const STRETCH_UNITS: f32 = 3.0;
/// Lying (from [`SLIDE_AFTER`] down), over [`SLIDE_WINDOW`] s with no hit: the pelvis moving more
/// than [`SLIDE_MOST`] units flat while no bone moves more than [`SLIDE_STIFF`] about it is a stiff
/// body sliding (Patrick's 23:16 clip: sliding in a frozen pose).
pub const SLIDE_AFTER: f32 = 1.0;
pub const SLIDE_WINDOW: f32 = 0.5;
pub const SLIDE_MOST: f32 = 15.0;
pub const SLIDE_STIFF: f32 = 4.0;
/// Rising with the pelvis under this share of its standing height, a hand (its node, the wrist)
/// within [`HAND_NEAR`] units of the ground at some frame: a rise with its hands planted (Patrick's
/// 23:16 clip: it floated up seated, no hands).
pub const HAND_LOW: f32 = 0.6;
pub const HAND_NEAR: f32 = 15.0;
/// The most against a wall (N) and on the floor (body weights) a body may carry.
pub const WALL_MOST: f32 = 20000.0;
pub const FLOOR_MOST: f32 = 25.0;
/// The most the hands and forearms carry, downed, whoever has the body (N; about five body
/// weights), as `[np pose]` says it: Patrick's 10:23 clip read 89 kN on them.
pub const HANDS_MOST: f32 = 4000.0;
/// Down or dead, no joint further out of the skeleton's limits (degrees).
pub const JOINT_MOST: f32 = 5.0;
/// Rising, no joint further out of the skeleton's limits (degrees): New Physics' squat takes the
/// thighs past the data's limits (40 to 46 degrees in the CI's rises); Patrick's 10:23 clip rose
/// from a heap with them about 82 out.
pub const RISING_JOINT_MOST: f32 = 50.0;
/// Down on New Physics' own (its refusals' frames), no joint further out of the skeleton's limits
/// (degrees): Patrick's 10:23 clip had the upper arms 167 degrees out while down.
pub const NP_DOWN_JOINT_MOST: f32 = 30.0;
/// Lying this long (s) before the joints are judged.
pub const LIMITS_AFTER: f32 = 0.25;
/// No body's node further under the floor (game units).
pub const UNDER_MOST: f32 = 5.0;
/// Stood again, the game's animation has it back within this (s).
pub const BACK_WITHIN: f32 = 6.0;
/// Down (or knocked down again mid-rise by a hit of at least [`LIGHT_HIT`]), it settles this
/// long (s) before its rise begins (Patrick's rule: settle 3 s, then rise; his 12:13 clips rose
/// 1.5 s and one frame after AMR knockdowns), [`SETTLE_SLACK`] a frame's slack.
pub const SETTLE_LEAST: f32 = 3.0;
pub const SETTLE_SLACK: f32 = 0.05;
/// A body Delirium has had never rises on New Physics' own for longer than this (s): its rise
/// is Delirium's (Patrick's 12:13 clip: handed back crouched against a rail, New Physics' own
/// balance went down and its own rise contorted for 80 s).
pub const NP_RISE_MOST: f32 = 0.25;
/// A hit of at least this (N s, an Anti-Materiel Rifle's 356 to 391) knocks the body back: its
/// pelvis at [`THROWN_SPEED`] m/s flat within [`THROWN_WITHIN`] s, and down within
/// [`THROWN_DOWN`] s (Patrick's 12:13 clips: balanced 0.6 s, then a heap where it stood).
pub const THROWN_HIT: f32 = 300.0;
pub const THROWN_SPEED: f32 = 1.5;
pub const THROWN_WITHIN: f32 = 0.3;
pub const THROWN_DOWN: f32 = 1.2;
/// Each rise stands (upright) within this long of its start (s; counted on the PC), unless a hit
/// of at least [`LIGHT_HIT`] knocks it down again on the way or it dies (Patrick's rule: up to 5 s to rise; his 18:52 clip
/// rose for 7.08 s on New Physics' own).
pub const RISE_MOST: f32 = 5.0;
/// Once Delirium has had the body, New Physics' own may carry it down at most this long at a time
/// (s): a refusal's frames, never the body left to it (Patrick's 18:52 clip: three retakes used by
/// the rail, New Physics kept it for 30 s).
pub const NP_DOWN_MOST: f32 = 0.5;
/// At New Physics' let-go to the game's animation, no body on screen moves more than this (game
/// units) or turns more than [`LET_GO_TURN_MOST`] (degrees) from the last frame drawn to the first
/// frame of the animation (Patrick's 14:56 clip: every stagger's end cut to a slightly different
/// place and pose, the blend cut short and the rest, up to 1.5 units and any turn, dropped in a
/// frame).
pub const LET_GO_CUT_MOST: f32 = 0.75;
/// A light hit that keeps it standing is let go to its animation within this (s) of its last hit
/// (2.0 to 2.5 in the CI's light hits; Patrick's 10:23 clip held a 9mm's stagger 4.5 s).
pub const LIGHT_LET_GO_MOST: f32 = 3.0;
pub const LET_GO_TURN_MOST: f32 = 2.0;
/// While New Physics has the actor its reference moves at most this far in a frame (game units):
/// the actor taken to the body whole at a step's end jumped 7 to 16 units (Patrick's 14:56 clip).
pub const ROOT_STEP_MOST: f32 = 3.0;

/// The pelvis over the floor (game units) and the torso's lean from upright (degrees) of a pose.
pub fn stance(drawn: &[(M3, V3)], floor: f32) -> Option<(f32, f32)> {
    let m = crate::new_physics::model();
    let pelvis = drawn.get(m.root)?.1;
    let head = m.body("Bip01 Head").and_then(|b| drawn.get(b))?.1;
    let up = sub(head, pelvis);
    let l = length(up);
    let lean = if l > 1e-3 {
        (up[2] / l).clamp(-1.0, 1.0).acos().to_degrees()
    } else {
        0.0
    };
    Some((pelvis[2] - floor, lean))
}

/// The most any body's node moved between two frames (game units).
pub fn moved_most(a: &[(M3, V3)], b: &[(M3, V3)]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| length(sub(x.1, y.1)))
        .fold(0.0, f32::max)
}

/// Each joint's length (its child's node from its parent's) as the skeleton's bind pose has it
/// (game units).
fn bone_lengths() -> &'static [f32] {
    static L: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let sk = ragdoll_core::np_skeleton::Skeleton::fnv();
        let bind = sk.bind_worlds();
        let m = crate::new_physics::model();
        let at: Vec<V3> = m
            .bodies
            .iter()
            .map(|b| sk.node(&b.node).map_or([0.0; 3], |n| bind[n].t))
            .collect();
        m.joints
            .iter()
            .map(|j| length(sub(at[j.child], at[j.parent])))
            .collect()
    })
}

/// The most stretched (or squashed) bone of a pose: how far off its length (game units), its
/// share of its length, and its name.
pub fn stretched(drawn: &[(M3, V3)]) -> (f32, f32, &'static str) {
    let m = crate::new_physics::model();
    let mut most = (0.0f32, 0.0f32, "");
    for (j, rest) in m.joints.iter().zip(bone_lengths()) {
        let (Some(a), Some(b)) = (drawn.get(j.child), drawn.get(j.parent)) else {
            continue;
        };
        let off = (length(sub(a.1, b.1)) - rest).abs();
        let share = off / rest.max(1.0);
        if off > STRETCH_UNITS && share > most.1 {
            most = (off, share, m.bodies[j.child].node.as_str());
        }
    }
    most
}

/// The ground under body `b` of frame `f` (its own, else the frame's floor).
fn ground_of(f: &Frame, b: usize) -> f32 {
    f.ground.get(b).copied().unwrap_or(f.floor)
}

/// Whether `owner` is a body lying down or dead (where the joint limits must hold).
fn lying(owner: &str) -> bool {
    owner.ends_with(" down") || owner.ends_with(" dead")
}

/// Each check's verdict for `frames` against `expect`, with `to_havok` the times the actor went
/// to the game's ragdoll and `corpse_held` whether the game kept the corpse's own ragdoll on the
/// pose drawn (`None`: not asked, the CI's stand-in).
pub fn judge(
    frames: &[Frame],
    expect: &Expect,
    to_havok: usize,
    corpse_held: Option<bool>,
) -> Vec<Check> {
    let mut out = Vec::new();
    let mut check = |name, pass, detail: String, counts| {
        out.push(Check {
            name,
            pass,
            detail,
            counts,
        })
    };
    let st = expect.standing.max(1.0);
    let poses: Vec<(f32, f32, f32)> = frames
        .iter()
        .filter_map(|f| stance(&f.drawn, f.floor).map(|(p, l)| (f.t, p, l)))
        .collect();
    let upright = |p: f32, l: f32| p >= UPRIGHT_PELVIS * st && l < UPRIGHT_LEAN;
    // Let go to its animation: the first frame drawn by nothing after one that was (the PC's first
    // frames, before the hit is drawn, read as let go at 0.0 s).
    let first_drawn = frames.iter().position(|f| !f.drawn.is_empty());
    let released = first_drawn.and_then(|d| {
        frames
            .iter()
            .skip(d)
            .position(|f| f.drawn.is_empty() && f.t > 0.0)
            .map(|i| i + d)
    });
    // Each frame's most moving body, its speed, and which it was. A jump is a move past
    // [`JUMP_MOST`] faster than [`SPEED_MOST`] too: a long frame's moves are its time's (Patrick's
    // trench on 538053e: a lying arm 16.8 units at 5 m/s over a 47 ms frame), its limit with it.
    let mut jump = (0.0f32, 0.0f32, "", JUMP_MOST);
    let mut worst = 0.0f32;
    let mut fastest = (0.0f32, 0.0f32, "");
    let names = &crate::new_physics::model().bodies;
    for w in frames.windows(2) {
        if w[0].drawn.is_empty() || w[1].drawn.is_empty() || w[1].dt <= 0.0 {
            continue;
        }
        let (b, d) = w[0]
            .drawn
            .iter()
            .zip(&w[1].drawn)
            .map(|(x, y)| length(sub(x.1, y.1)))
            .enumerate()
            .fold((0, 0.0f32), |a, b| if b.1 > a.1 { b } else { a });
        let name = names.get(b).map_or("", |n| n.node.as_str());
        let allowed = jump_allowed(w[1].dt);
        if d / allowed > worst {
            worst = d / allowed;
            jump = (d, w[1].t, name, allowed);
        }
        let v = d / UNITS / w[1].dt;
        if v > fastest.0 {
            fastest = (v, w[1].t, name);
        }
    }
    if expect.stays_standing {
        // The lowest the pelvis came, when and who had the body then (the PC's lowest was only a
        // number: Patrick's run on fcb591c, 56 of 67 on every flat light hit).
        let lowest = frames
            .iter()
            .filter_map(|f| stance(&f.drawn, f.floor).map(|(p, _)| (p, f.t, f.owner)))
            .fold(None, |a: Option<(f32, f32, &str)>, b| match a {
                Some(x) if x.0 <= b.0 => Some(x),
                _ => Some(b),
            });
        let low = lowest.map_or(f32::INFINITY, |l| l.0);
        check(
            "light hit stays standing",
            low >= STANDING_LOW * st,
            match lowest {
                Some((p, t, owner)) => format!(
                    "the pelvis at least {p:.0} u over the floor of {st:.0} standing (at {t:.2} s, \
                     {owner}; at least {:.0})",
                    STANDING_LOW * st
                ),
                None => "never drawn".into(),
            },
            Where::Pc,
        );
        let last = poses.last().copied();
        let ok = released.is_some() || last.is_some_and(|(_, p, l)| upright(p, l));
        check(
            "recovers upright",
            ok,
            match (released, last) {
                (Some(i), _) => format!("back to the animation at {:.1} s", frames[i].t),
                (None, Some((_, p, l))) => {
                    format!("at the end the pelvis {p:.0} u, the torso {l:.0} degrees")
                }
                (None, None) => "never drawn".into(),
            },
            Where::Pc,
        );
        // From its last hit to the let-go to its animation.
        let hit_at = frames
            .iter()
            .filter(|f| f.hit > 0.0)
            .map(|f| f.t)
            .fold(f32::NEG_INFINITY, f32::max);
        let held = match released {
            Some(i) if hit_at.is_finite() => frames[i].t - hit_at,
            _ => frames.last().map_or(0.0, |f| f.t) - hit_at.max(0.0),
        };
        check(
            "a light hit let go in time",
            held <= LIGHT_LET_GO_MOST,
            format!(
                "let go {held:.2} s after its last hit{} (at most {LIGHT_LET_GO_MOST:.1})",
                if released.is_some() {
                    ""
                } else {
                    ", never let go"
                }
            ),
            Where::Both,
        );
    }
    if expect.rises {
        // From the fall of its last heavy hit (one knocking it down again as it rose begins its
        // settle again).
        let heavy_at = frames
            .iter()
            .filter(|f| f.hit >= LIGHT_HIT)
            .map(|f| f.t)
            .fold(f32::NEG_INFINITY, f32::max);
        // Down by its pose, or downed (New Physics' downed controller has it) and not upright:
        // thrown back against a rail, it lies propped on the bar standing (Patrick's 18:52 clip),
        // and stands from there.
        let down_at = frames
            .iter()
            .filter(|f| f.t >= heavy_at)
            .find(|f| {
                stance(&f.drawn, f.floor).is_some_and(|(p, l)| {
                    p < 0.55 * st || l > 60.0 || f.down && !f.dead && !upright(p, l)
                })
            })
            .map(|f| f.t);
        let up_at = down_at.and_then(|d| {
            poses
                .iter()
                .find(|p| p.0 > d && upright(p.1, p.2))
                .map(|p| p.0)
        });
        check(
            "rise reaches upright in time",
            match (down_at, up_at) {
                (Some(d), Some(u)) => u - d <= RISE_BUDGET,
                _ => false,
            },
            match (down_at, up_at) {
                (None, _) => "never went down".into(),
                (Some(d), None) => format!("down at {d:.1} s, never upright"),
                (Some(d), Some(u)) => {
                    format!(
                        "down at {d:.1} s, upright at {u:.1} s ({:.1} s, at most {RISE_BUDGET:.0})",
                        u - d
                    )
                }
            },
            Where::Pc,
        );
        // No snap: a second either side of the first upright frame.
        let snap = up_at.map(|u| {
            frames
                .windows(2)
                .filter(|w| {
                    (w[1].t - u).abs() <= 1.0 && !w[0].drawn.is_empty() && !w[1].drawn.is_empty()
                })
                .map(|w| moved_most(&w[0].drawn, &w[1].drawn))
                .fold(0.0f32, f32::max)
        });
        check(
            "the rise ends with no snap",
            snap.is_some_and(|s| s <= SNAP_MOST),
            match snap {
                Some(s) => format!("a bone at most {s:.1} u in a frame at the end of the rise (at most {SNAP_MOST:.0})"),
                None => "the rise never ended upright".into(),
            },
            Where::Both,
        );
    }
    if expect.rises || expect.stays_standing {
        let back = released.map(|i| frames[i].t);
        let up = poses.iter().rev().find(|p| upright(p.1, p.2)).map(|p| p.0);
        check(
            "the AI has it again",
            match (back, up) {
                (Some(b), Some(u)) => b - u <= BACK_WITHIN || b <= u,
                (Some(_), None) => true,
                _ => false,
            },
            match back {
                Some(b) => format!("New Physics let it go to its animation at {b:.1} s"),
                None => "New Physics never let it go".into(),
            },
            Where::Both,
        );
    }
    if expect.dies {
        let delirium = frames.iter().any(|f| f.owner == "delirium dead");
        check(
            "the corpse is Delirium's",
            delirium && to_havok == 0 && corpse_held != Some(false),
            format!(
                "a Delirium corpse {}, the game's ragdoll held on its pose {}",
                if delirium { "yes" } else { "no" },
                match corpse_held {
                    Some(true) => "yes (lootable, draggable)",
                    Some(false) => "no",
                    None => "(not asked here)",
                }
            ),
            Where::Both,
        );
    }
    // The cut at each let-go: the bodies on screen frame to frame around it (New Physics' last
    // frame drawn, the release, the game's animation's first frames).
    let mut cut = (0.0f32, 0.0f32, 0.0f32, 0usize);
    for i in 1..frames.len() {
        if !(frames[i - 1].owner != "animation" && frames[i].owner == "animation") {
            continue;
        }
        cut.3 += 1;
        for k in i.saturating_sub(1)..(i + 2).min(frames.len() - 1) {
            let (a, b) = (&frames[k], &frames[k + 1]);
            if a.shown.len() != b.shown.len() || a.shown.is_empty() {
                continue;
            }
            for (x, y) in a.shown.iter().zip(&b.shown) {
                let moved = length(sub(y.1, x.1));
                let turned = ragdoll_core::np_skeleton::angle_between(&x.0, &y.0).to_degrees();
                if moved > cut.0 || turned > cut.1 {
                    cut.2 = b.t;
                }
                cut.0 = cut.0.max(moved);
                cut.1 = cut.1.max(turned);
            }
        }
    }
    check(
        "no cut at the let-go",
        cut.0 <= LET_GO_CUT_MOST && cut.1 <= LET_GO_TURN_MOST,
        if cut.3 == 0 {
            "never let go while watched".into()
        } else {
            format!(
                "{} let-go(s): a body on screen at most {:.2} u and {:.1} degrees from the last \
                 frame drawn to the animation's first (at {:.2} s; at most {LET_GO_CUT_MOST} u and \
                 {LET_GO_TURN_MOST} degrees)",
                cut.3, cut.0, cut.1, cut.2
            )
        },
        Where::Both,
    );
    // The actor's reference while New Physics has it standing (staggering, stepping, let go): never
    // a jump. Down, the reference keeps up with the body however it is thrown (it is not drawn:
    // the body is).
    let mut root = (0.0f32, 0.0f32);
    for w in frames.windows(2) {
        let held =
            w[0].owner != "animation" && w[1].owner != "animation" && !w[0].down && !w[1].down;
        if !held || w[0].root == [0.0; 3] || w[1].root == [0.0; 3] {
            continue;
        }
        let d = length(sub(w[1].root, w[0].root));
        if d > root.0 {
            root = (d, w[1].t);
        }
    }
    check(
        "the actor's reference never jumps",
        root.0 <= ROOT_STEP_MOST,
        format!(
            "the actor's reference at most {:.1} u in a frame while New Physics had it standing (at \
             {:.2} s; at most {ROOT_STEP_MOST:.0})",
            root.0, root.1
        ),
        Where::Both,
    );
    check(
        "no pose jumps",
        jump.0 <= jump.3,
        format!(
            "a bone at most {:.1} u in a frame ({} at {:.1} s; at most {:.0})",
            jump.0, jump.2, jump.1, jump.3
        ),
        Where::Both,
    );
    let over = poses.iter().map(|p| p.1 - st).fold(0.0f32, f32::max);
    let wall = frames.iter().map(|f| f.wall).fold(0.0f32, f32::max);
    let floor_load = frames.iter().map(|f| f.floor_load).fold(0.0f32, f32::max);
    check(
        "no launch",
        fastest.0 <= SPEED_MOST
            && wall <= WALL_MOST
            && floor_load <= FLOOR_MOST
            && over <= OVER_STANDING,
        format!(
            "the fastest bone {:.1} m/s ({} at {:.1} s; at most {SPEED_MOST:.0}), the pelvis at most \
             {over:.0} u over standing (at most {OVER_STANDING:.0}), a wall at most {wall:.0} N \
             (at most {WALL_MOST:.0}), the floor at most {floor_load:.1} body weights (at most {FLOOR_MOST:.0})",
            fastest.0, fastest.2, fastest.1
        ),
        Where::Both,
    );
    // The open hit's most so far: the frame it first reached its most, and who had the body.
    let hands = frames.iter().map(|f| f.hands).fold(0.0f32, f32::max);
    let hands_at = frames
        .iter()
        .find(|f| f.hands >= hands && hands > 0.0)
        .map_or((0.0, ""), |f| (f.t, f.owner));
    check(
        "hands carry a body's load",
        hands <= HANDS_MOST,
        format!(
            "the hands and forearms at most {hands:.0} N (at {:.2} s, {}; at most {HANDS_MOST:.0})",
            hands_at.0, hands_at.1
        ),
        Where::Both,
    );
    // The pelvis's fastest way up over a tenth of a second: a rise its own pace, never stood up in
    // a moment (Patrick's 12:56 clip: a head hit mid-rise, "snaps instantly into a standing idle
    // pose"), never thrown up.
    let heights: Vec<(f32, f32)> = frames
        .iter()
        .filter_map(|f| stance(&f.drawn, f.floor).map(|(h, _)| (f.t, h)))
        .collect();
    let mut up_most = (0.0f32, 0.0f32);
    let mut j = 0;
    for i in 0..heights.len() {
        j = j.max(i);
        while j < heights.len() && heights[j].0 - heights[i].0 < UP_WINDOW {
            j += 1;
        }
        let Some(&(t1, h1)) = heights.get(j) else {
            break;
        };
        let v = (h1 - heights[i].1) / UNITS / (t1 - heights[i].0);
        if v > up_most.0 {
            up_most = (v, heights[i].0);
        }
    }
    check(
        "the pelvis never jumps up",
        up_most.0 <= UP_MOST,
        format!(
            "the pelvis up at most {:.2} m/s over {UP_WINDOW:.1} s (at {:.1} s; at most {UP_MOST:.1})",
            up_most.0, up_most.1
        ),
        Where::Both,
    );
    // Judged once it has lain a moment ([`LIMITS_AFTER`]): a rise cut back down starts from New
    // Physics' rise pose (its thighs past the data's limits, as its squat has them), brought in
    // over a few of Delirium's steps.
    let mut lying_for = 0.0f32;
    let mut joint = 0.0f32;
    for f in frames {
        if lying(f.owner) && !f.drawn.is_empty() {
            lying_for += f.dt;
            if lying_for >= LIMITS_AFTER {
                joint = joint.max(crate::delirium_np::into_limits(&f.drawn, 0).1.to_degrees());
            }
        } else {
            lying_for = 0.0;
        }
    }
    check(
        "no joint past its limit while down",
        joint <= JOINT_MOST,
        format!(
            "a joint at most {joint:.1} degrees out while down or dead (at most {JOINT_MOST:.0})"
        ),
        Where::Both,
    );
    // Rising: Delirium's or New Physics' rise, the worst joint out of the data's limits.
    let mut rising_out = (0.0f32, 0.0f32, "");
    for f in frames.iter().filter(|f| !f.drawn.is_empty()) {
        if f.rising || f.owner.ends_with(" rise") {
            let (_, out, worst) = crate::delirium_np::into_limits(&f.drawn, 0);
            if out.to_degrees() > rising_out.0 {
                rising_out = (out.to_degrees(), f.t, worst);
            }
        }
    }
    check(
        "no joint far past its limit rising",
        rising_out.0 <= RISING_JOINT_MOST,
        format!(
            "a joint at most {:.1} degrees out rising ({} at {:.1} s; at most {RISING_JOINT_MOST:.0})",
            rising_out.0, rising_out.2, rising_out.1
        ),
        Where::Both,
    );
    // Down on New Physics' own (not rising): the worst joint out of the data's limits.
    let mut np_down_out = (0.0f32, 0.0f32, "");
    for f in frames.iter().filter(|f| !f.drawn.is_empty()) {
        if f.down && !f.rising && f.owner == "new physics" {
            let (_, out, worst) = crate::delirium_np::into_limits(&f.drawn, 0);
            if out.to_degrees() > np_down_out.0 {
                np_down_out = (out.to_degrees(), f.t, worst);
            }
        }
    }
    check(
        "no joint far past its limit down on New Physics",
        np_down_out.0 <= NP_DOWN_JOINT_MOST,
        format!(
            "a joint at most {:.1} degrees out down on New Physics ({} at {:.1} s; at most \
             {NP_DOWN_JOINT_MOST:.0})",
            np_down_out.0, np_down_out.2, np_down_out.1
        ),
        Where::Both,
    );
    // Each body against the ground under it (a trench's dirt, a slope), not the pelvis' floor.
    let mut under = (f32::NEG_INFINITY, 0.0f32, "");
    for f in frames.iter().filter(|f| !f.drawn.is_empty()) {
        for (b, body) in f.drawn.iter().enumerate() {
            let d = ground_of(f, b) - body.1[2];
            if d > under.0 {
                under = (d, f.t, crate::new_physics::model().bodies[b].node.as_str());
            }
        }
    }
    check(
        "never under the ground",
        under.0 <= UNDER_MOST,
        format!(
            "the lowest node {:.1} u under the ground under it at most ({} at {:.1} s; at most \
             {UNDER_MOST:.0})",
            under.0.max(0.0),
            under.2,
            under.1
        ),
        Where::Both,
    );
    // No limb stretched off its bone's length.
    let mut stretch = (0.0f32, 0.0f32, "", 0.0f32);
    for f in frames.iter().filter(|f| !f.drawn.is_empty()) {
        let (off, share, name) = stretched(&f.drawn);
        if share > stretch.1 {
            stretch = (off, share, name, f.t);
        }
    }
    check(
        "no limb stretched",
        stretch.1 <= STRETCH_SHARE,
        if stretch.2.is_empty() {
            format!(
                "every bone within {STRETCH_UNITS:.0} u of its length (at most {:.0}% off)",
                STRETCH_SHARE * 100.0
            )
        } else {
            format!(
                "{} {:.1} u ({:.0}%) off its length at {:.1} s (at most {:.0}%)",
                stretch.2,
                stretch.0,
                stretch.1 * 100.0,
                stretch.3,
                STRETCH_SHARE * 100.0
            )
        },
        Where::Both,
    );
    // A light hit never downs it: lying within a few seconds of one with no heavier hit since.
    // A light hit only, no heavy one within [`LIGHT_DOWN_WITHIN`] before it either (a 9mm a tenth
    // of a second after a heavy hit is not what downed the body).
    let mut felled: Option<(f32, f32)> = None;
    let mut light: Option<f32> = None;
    let mut heavy_at = f32::NEG_INFINITY;
    for f in frames {
        if f.hit >= LIGHT_HIT {
            light = None;
            heavy_at = f.t;
        } else if f.hit > 0.0 && !lying(f.owner) && !f.dead && f.t - heavy_at > LIGHT_DOWN_WITHIN {
            light.get_or_insert(f.t);
        }
        if let Some(at) = light {
            if f.t - at > LIGHT_DOWN_WITHIN {
                light = None;
            } else if lying(f.owner) && !f.dead && felled.is_none() {
                felled = Some((at, f.t));
            }
        }
    }
    check(
        "a light hit never downs it",
        felled.is_none(),
        match felled {
            Some((h, d)) => format!("a light hit at {h:.1} s, down at {d:.1} s"),
            None => "no light hit downed it".into(),
        },
        Where::Both,
    );
    // Each rise begun only after its settle: [`SETTLE_LEAST`] since it went down, or since a hit
    // of at least [`LIGHT_HIT`] knocked it down again as it lay or rose.
    let mut down_from: Option<f32> = None;
    let mut was_rising = false;
    let mut short: Option<(f32, f32)> = None;
    let mut rises = 0;
    for f in frames {
        if !f.down {
            down_from = None;
        } else if down_from.is_none() || f.hit >= LIGHT_HIT {
            down_from = Some(f.t);
        }
        if f.rising && !was_rising {
            rises += 1;
            if let Some(d) = down_from {
                let settled = f.t - d;
                if settled + SETTLE_SLACK < SETTLE_LEAST && short.map_or(true, |s| settled < s.1) {
                    short = Some((f.t, settled));
                }
            }
        }
        was_rising = f.rising;
    }
    check(
        "it settles before it rises",
        short.is_none(),
        match short {
            Some((t, s)) => format!(
                "a rise began at {t:.2} s, {s:.2} s after it went down (at least \
                 {SETTLE_LEAST:.0})"
            ),
            None => {
                format!("{rises} rise(s), each at least {SETTLE_LEAST:.0} s after it went down")
            }
        },
        Where::Both,
    );
    // A body Delirium has had: its rise is Delirium's, never New Physics' own for more than a
    // moment (a refusal's frame).
    let mut np_rise = (0.0f32, 0.0f32);
    if let Some(h) = frames.iter().position(|f| f.owner.starts_with("delirium")) {
        let mut run = 0.0f32;
        for f in &frames[h..] {
            if f.rising && f.owner == "new physics" {
                run += f.dt;
                if run > np_rise.0 {
                    np_rise = (run, f.t);
                }
            } else {
                run = 0.0;
            }
        }
    }
    check(
        "every rise on Delirium",
        np_rise.0 <= NP_RISE_MOST,
        if np_rise.0 > 0.0 {
            format!(
                "rising on New Physics' own at most {:.2} s (to {:.1} s; at most {NP_RISE_MOST:.2})",
                np_rise.0, np_rise.1
            )
        } else {
            "never rising on New Physics' own once Delirium had it".into()
        },
        Where::Both,
    );
    // A heavy hit on a standing body knocks it back and down.
    let root = crate::new_physics::model().root;
    let mut weak: Option<(f32, f32, Option<f32>)> = None;
    let mut heavy = 0;
    for (i, f) in frames.iter().enumerate() {
        if f.hit < THROWN_HIT || f.down || f.dead {
            continue;
        }
        heavy += 1;
        let mut fastest = 0.0f32;
        let mut down_at = None;
        for w in frames[i..].windows(2) {
            if w[1].t - f.t > THROWN_DOWN.max(THROWN_WITHIN) {
                break;
            }
            if w[1].t - f.t <= THROWN_WITHIN && w[1].dt > 0.0 {
                if let (Some(a), Some(b)) = (w[0].drawn.get(root), w[1].drawn.get(root)) {
                    let flat = length([b.1[0] - a.1[0], b.1[1] - a.1[1], 0.0]);
                    fastest = fastest.max(flat / UNITS / w[1].dt);
                }
            }
            if down_at.is_none() && (w[1].down || lying(w[1].owner)) {
                down_at = Some(w[1].t - f.t);
            }
        }
        if fastest < THROWN_SPEED || down_at.is_none() {
            weak.get_or_insert((f.t, fastest, down_at));
        }
    }
    check(
        "a heavy hit knocks it back",
        weak.is_none(),
        match weak {
            Some((t, v, d)) => format!(
                "the hit at {t:.2} s: the pelvis at most {v:.2} m/s flat within {THROWN_WITHIN:.1} \
                 s (at least {THROWN_SPEED:.1}), {}",
                match d {
                    Some(d) => format!("down {d:.2} s after"),
                    None => format!("not down within {THROWN_DOWN:.1} s"),
                }
            ),
            None => format!("{heavy} heavy hit(s) standing, each thrown back and down"),
        },
        Where::Pc,
    );
    // Each rise stands within [`RISE_MOST`] of its start (a heavy hit on the way begins it again).
    let mut slow: Option<(f32, Option<f32>)> = None;
    let mut started: Option<f32> = None;
    for (i, f) in frames.iter().enumerate() {
        if f.hit >= LIGHT_HIT || f.dead {
            started = None;
        }
        let was = i > 0 && frames[i - 1].rising;
        if f.rising && !was && started.is_none() {
            started = Some(f.t);
        }
        if let Some(t0) = started {
            let up = stance(&f.drawn, f.floor).is_some_and(|(p, l)| upright(p, l));
            if up && !f.down {
                if f.t - t0 > RISE_MOST {
                    slow.get_or_insert((t0, Some(f.t - t0)));
                }
                started = None;
            } else if f.t - t0 > RISE_MOST + 1e-3 && !f.drawn.is_empty() {
                slow.get_or_insert((t0, None));
                started = None;
            }
        }
    }
    check(
        "each rise stands within 5 s",
        slow.is_none(),
        match slow {
            Some((t0, Some(d))) => {
                format!("a rise from {t0:.1} s stood after {d:.1} s (at most {RISE_MOST:.0})")
            }
            Some((t0, None)) => format!("a rise from {t0:.1} s not standing {RISE_MOST:.0} s on"),
            None => format!("every rise stood within {RISE_MOST:.0} s"),
        },
        // The stand-in's rise is New Physics' pose followed, not Delirium's own: its time is
        // the PC's to judge.
        Where::Pc,
    );
    // Once Delirium has had the body, New Physics' own never keeps it down.
    let mut np_down = (0.0f32, 0.0f32);
    if let Some(h) = frames.iter().position(|f| f.owner.starts_with("delirium")) {
        let mut run = 0.0f32;
        for f in &frames[h..] {
            if f.down && f.owner == "new physics" && !f.dead {
                run += f.dt;
                if run > np_down.0 {
                    np_down = (run, f.t);
                }
            } else {
                run = 0.0;
            }
        }
    }
    check(
        "Delirium keeps the body",
        np_down.0 <= NP_DOWN_MOST,
        if np_down.0 > 0.0 {
            format!(
                "down on New Physics' own at most {:.2} s (to {:.1} s; at most {NP_DOWN_MOST:.1})",
                np_down.0, np_down.1
            )
        } else {
            "never down on New Physics' own once Delirium had it".into()
        },
        Where::Both,
    );
    // Never up (rising or standing) with the world through its torso.
    let through = frames
        .iter()
        .find(|f| {
            let standing = !f.down && stance(&f.drawn, f.floor).is_some_and(|(p, l)| upright(p, l));
            f.through && !f.dead && (f.rising || standing)
        })
        .map(|f| f.t);
    check(
        "never up through the world",
        through.is_none(),
        match through {
            Some(t) => {
                format!("the world's collision through its torso at {t:.2} s, rising or standing")
            }
            None => "never rising or standing through the world".into(),
        },
        Where::Both,
    );
    // Down again of its own: lying again with no hit just before.
    let mut last_hit = f32::NEG_INFINITY;
    let mut was_lying = false;
    let mut again = Vec::new();
    for f in frames {
        if f.hit > 0.0 {
            last_hit = f.t;
        }
        let now = lying(f.owner) && !f.dead;
        if now && !was_lying && f.t - last_hit > DOWN_AGAIN_HIT {
            again.push(f.t);
        }
        if !f.drawn.is_empty() || f.owner == "animation" {
            was_lying = now;
        }
    }
    check(
        "never down again of its own",
        again.is_empty(),
        if again.is_empty() {
            "every time down came of a hit".into()
        } else {
            format!(
                "down {} times with no hit in the {DOWN_AGAIN_HIT:.1} s before (first at {:.1} s)",
                again.len(),
                again[0]
            )
        },
        Where::Both,
    );
    // No stiff body sliding while it lies.
    let mut slide = (0.0f32, 0.0f32);
    let mut down_since: Option<f32> = None;
    let mut window: Vec<&Frame> = Vec::new();
    for f in frames {
        let down = lying(f.owner) && !f.drawn.is_empty();
        if !down || f.hit > 0.0 {
            down_since = if down { Some(f.t) } else { None };
            window.clear();
            continue;
        }
        let since = *down_since.get_or_insert(f.t);
        if f.t - since < SLIDE_AFTER {
            continue;
        }
        window.push(f);
        while window.len() > 1 && f.t - window[0].t > SLIDE_WINDOW {
            window.remove(0);
        }
        let a = window[0];
        if f.t - a.t + 1e-4 < SLIDE_WINDOW {
            continue;
        }
        let (pa, pb) = (a.drawn[root].1, f.drawn[root].1);
        let flat = length([pb[0] - pa[0], pb[1] - pa[1], 0.0]);
        let shape = a
            .drawn
            .iter()
            .zip(&f.drawn)
            .map(|(x, y)| length(sub(sub(y.1, pb), sub(x.1, pa))))
            .fold(0.0f32, f32::max);
        if shape <= SLIDE_STIFF && flat > slide.0 {
            slide = (flat, f.t);
        }
    }
    check(
        "never sliding while limp",
        slide.0 <= SLIDE_MOST,
        format!(
            "a stiff body slid at most {:.1} u in {SLIDE_WINDOW:.1} s lying (at {:.1} s; at most \
             {SLIDE_MOST:.0})",
            slide.0, slide.1
        ),
        Where::Both,
    );
    // Each rise that lifts the pelvis from low (under [`HAND_LOW`] of standing) to over it: a hand
    // planted while it was low. A rise cut short low (a death, a hit) lifted nothing.
    let hands: Vec<usize> = ["Bip01 L Hand", "Bip01 R Hand"]
        .iter()
        .filter_map(|n| crate::new_physics::model().body(n))
        .collect();
    let (mut rises, mut handless, mut low, mut planted, mut lifted) = (0, 0, false, false, false);
    let mut first_bad: Option<f32> = None;
    let mut was_rising = false;
    for f in frames {
        let rising = f.rising && !f.drawn.is_empty() && !f.dead;
        if rising {
            if let Some((p, _)) = stance(&f.drawn, f.floor) {
                if p >= HAND_LOW * st && low {
                    lifted = true;
                }
                if p < HAND_LOW * st {
                    low = true;
                    if hands.iter().any(|&h| {
                        f.drawn
                            .get(h)
                            .is_some_and(|b| b.1[2] - ground_of(f, h) <= HAND_NEAR)
                    }) {
                        planted = true;
                    }
                }
            }
        }
        if was_rising && !rising {
            if lifted {
                rises += 1;
                if !planted {
                    handless += 1;
                    first_bad.get_or_insert(f.t);
                }
            }
            low = false;
            planted = false;
            lifted = false;
        }
        was_rising = rising;
    }
    if was_rising && lifted {
        rises += 1;
        if !planted {
            handless += 1;
        }
    }
    check(
        "every rise with its hands planted",
        handless == 0,
        if rises == 0 {
            "no rise from the ground".into()
        } else {
            format!(
                "{handless} of {rises} rises from the ground with no hand within {HAND_NEAR:.0} u of \
                 it{}",
                first_bad.map_or(String::new(), |t| format!(" (first ending at {t:.1} s)"))
            )
        },
        Where::Both,
    );
    let havok_frames = frames.iter().filter(|f| f.havok).count();
    check(
        "never the game's ragdoll",
        to_havok == 0 && havok_frames == 0,
        format!(
            "{to_havok} hand-overs to the game's ragdoll, {havok_frames} frames waiting for one"
        ),
        Where::Both,
    );
    out
}

/// The results' lines for a scenario: `PASS|FAIL <scenario>: <check> (<where>): <figures>`, and
/// whether every check that counts here passed (`on_pc`: the player's PC, where every check counts).
pub fn lines(scenario: &str, checks: &[Check], on_pc: bool) -> (Vec<String>, bool) {
    let mut all = true;
    let lines = checks
        .iter()
        .map(|c| {
            let counts = on_pc || c.counts == Where::Both;
            if counts && !c.pass {
                all = false;
            }
            format!(
                "{} {scenario}: {} ({}): {}",
                match (c.pass, counts) {
                    (true, _) => "PASS",
                    (false, true) => "FAIL",
                    (false, false) => "INFO",
                },
                c.name,
                match c.counts {
                    Where::Both => "PC and CI",
                    Where::Pc => "PC only",
                },
                c.detail
            )
        })
        .collect();
    (lines, all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing_pose(at: V3) -> Vec<(M3, V3)> {
        let sk = ragdoll_core::np_skeleton::Skeleton::fnv();
        let bind = sk.bind_worlds();
        crate::new_physics::model()
            .bodies
            .iter()
            .map(|b| {
                let w = &bind[sk.node(&b.node).unwrap()];
                (w.r, ragdoll_core::flinch::add(w.t, at))
            })
            .collect()
    }

    fn frames_of(poses: &[Vec<(M3, V3)>], owner: &'static str) -> Vec<Frame> {
        poses
            .iter()
            .enumerate()
            .map(|(i, p)| Frame {
                t: i as f32 / 60.0,
                dt: 1.0 / 60.0,
                drawn: p.clone(),
                floor: 0.0,
                owner,
                ..Default::default()
            })
            .collect()
    }

    /// A body that stands still passes the light hit's checks; one that sinks to half its height
    /// fails "stays standing"; a jump of 40 units in a frame fails "no pose jumps" and "no
    /// launch"; a hand-over to the game's ragdoll fails "never the game's ragdoll".
    #[test]
    fn the_checks_tell_a_good_run_from_a_bad_one() {
        let pose = standing_pose([0.0; 3]);
        let st = stance(&pose, 0.0).unwrap().0;
        let expect = Expect {
            stays_standing: true,
            standing: st,
            ..Default::default()
        };
        let mut good = frames_of(&vec![pose.clone(); 120], "delirium hit");
        good.push(Frame {
            t: 2.1,
            dt: 1.0 / 60.0,
            ..Default::default()
        });
        let checks = judge(&good, &expect, 0, None);
        assert!(checks.iter().all(|c| c.pass), "{checks:?}");
        let sunk: Vec<_> = (0..120)
            .map(|i| standing_pose([0.0, 0.0, -(i as f32) * 0.3]))
            .collect();
        let checks = judge(&frames_of(&sunk, "delirium hit"), &expect, 0, None);
        assert!(
            !checks
                .iter()
                .find(|c| c.name == "light hit stays standing")
                .unwrap()
                .pass
        );
        let mut jumped = vec![pose.clone(); 60];
        jumped.push(standing_pose([40.0, 0.0, 0.0]));
        let checks = judge(&frames_of(&jumped, "delirium hit"), &expect, 1, None);
        let find = |n: &str| checks.iter().find(|c| c.name == n).unwrap().pass;
        assert!(!find("no pose jumps") && !find("no launch") && !find("never the game's ragdoll"));
        // A long frame (Patrick's trench on 538053e: five 47 ms frames) moves a lying arm 16.8
        // units at 5 m/s: no jump; the same 16.8 units in a 60th of a second is one.
        let mut slow = frames_of(&vec![pose.clone(); 60], "delirium down");
        let mut moved = slow.last().unwrap().clone();
        moved.t += 0.047;
        moved.dt = 0.047;
        moved.drawn = standing_pose([16.8, 0.0, 0.0]);
        slow.push(moved.clone());
        let slow_checks = judge(&slow, &expect, 0, None);
        let jumps = |c: &[Check]| c.iter().find(|c| c.name == "no pose jumps").unwrap().pass;
        assert!(jumps(&slow_checks), "{slow_checks:?}");
        slow.last_mut().unwrap().dt = 1.0 / 60.0;
        assert!(!jumps(&judge(&slow, &expect, 0, None)));
        let (lines, all) = lines("light-standing", &checks, false);
        assert!(
            !all && lines
                .iter()
                .any(|l| l.starts_with("FAIL light-standing: no pose jumps"))
        );
        assert!(lines
            .iter()
            .any(|l| l.starts_with("INFO") || l.starts_with("PASS")));
    }
}
