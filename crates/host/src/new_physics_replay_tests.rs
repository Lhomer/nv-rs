//! The hit reactions' replays in CI (`crate::physics_replay`): each scenario run through New
//! Physics' own path on the tests' mannequin (`crate::rig_fixture`, FNV's tree laid out, no game
//! file) with Delirium's stand-in body (`crate::delirium_stand_in`), watched as the game's
//! self-test watches it, and judged by the same checks (`crate::physics_checks`). The checks that
//! count here are the integration's own (`Where::Both`); what only Delirium's own body can show
//! (`Where::Pc`) is said as INFO. A replay recorded by the game's self-test on the player's PC runs
//! the same way: `NV_PHYSICS_REPLAY=<file> cargo test -p host --lib replay_from_the_file --
//! --nocapture`.

use super::*;
use crate::physics_checks::{self, Frame};
use crate::physics_replay::{self, Scenario};
use crate::rig_fixture::{self, Fixture, Ground, ACTOR};

/// Where the tests' actor's base form and ragdoll controller are made up (inside the fixture's
/// memory, past what it lays out).
const FAKE_BASE: u32 = 0x0200_e000;
const FAKE_CONTROLLER: u32 = 0x0200_e800;

/// Failures found by the replay and open (each its scenario, its check and why, reported to
/// Patrick): tracked here, never hidden. The test fails on any other failure, and on one of these
/// passing (it is then fixed: take it off the list).
///
/// `rise-knockdown: hands carry a body's load` (Patrick's 10:23 clip, its hands at 89 kN):
/// knocked down mid-rise by an Anti-Materiel Rifle round, lying on Delirium, the hands read 12 kN
/// (5 to 8 each, the forearms nothing) though the body lies still. New Physics' bodies are put on
/// Delirium's pose each frame and its hands' capsules (3.4 units round) lie a few units in the
/// ground there; the step's floor holds them out against their own wrist joint every frame, and
/// that is what is read. Neither lifting the hands out (it breaks the wrist joint) nor turning
/// them up about it (past the wrist's hinge limit) brings it down.
const KNOWN_OPEN: &[(&str, &str)] = &[(RISE_KNOCKDOWN, HANDS)];
const RISE_KNOCKDOWN: &str = "rise-knockdown";
const HANDS: &str = "hands carry a body's load";

/// `downed-face-down: no joint far past its limit rising`, open on each of Patrick's PC runs
/// (his 10:23 clip: the thighs about 82 degrees out rising from a heap): the rise from the front
/// folds both thighs to 125 degrees from standing (82 past the data's cone) while the pelvis is
/// still 16 to 25 units up, and holds them there until it stands. Its kneel puts each foot 0.35 m
/// behind a hip still under a thigh's length off the ground, so the knee is bent forward under the
/// body. Its hands read 7.7 to 9.1 kN lying on Delirium (as [`KNOWN_OPEN`]'s rise-knockdown).
const FACE_DOWN: &str = "downed-face-down";
const RISING_JOINTS: &str = "no joint far past its limit rising";

/// Open over Patrick's PC run on 5f52c0e (`replays/pc-5f52c0e.txt`), each reported to him: the
/// face-down rise's thighs and its hands lying ([`FACE_DOWN`]), the trench's hands lying (9.8 kN).
/// Fixed before: `downed-face-down` (New Physics' rise sat up, never brought its feet under it and was given up)
/// stands since Delirium's pose lying is drawn out of the ground (`delirium_np::lift_out`): its
/// rise had begun with New Physics' bodies put into the floor under the stand-in lying flat.
/// `trench` (made-up bumps, 37-degree slopes everywhere) passes since the actor's nudge clear of
/// them is capped (Patrick's 14:56 clip).
const KNOWN_OPEN_PC_5F52C0E: &[(&str, &str)] = &[
    (FACE_DOWN, HANDS),
    (FACE_DOWN, RISING_JOINTS),
    ("trench", HANDS),
];

/// The way from the player through the target (flat, unit): the way its plan's first hit from the
/// front pushes (from behind, the other way); a scenario with no plan, its first hit's.
fn away(s: &Scenario) -> [f32; 2] {
    use crate::physics_selftest::{Act, From};
    let d = s.hits.first().map_or([0.0, -1.0, 0.0], |h| h.3);
    let back = crate::physics_selftest::PLANS
        .iter()
        .find(|p| p.name == s.name)
        .and_then(|p| {
            p.acts.iter().find_map(|a| match a {
                Act::Hit(_, _, from) => Some(*from == From::Back),
                _ => None,
            })
        })
        .unwrap_or(false);
    let k = if back { -1.0 } else { 1.0 };
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    [k * d[0] / l, k * d[1] / l]
}

/// The phone's range's obstacles behind a target at `at` (`away` from the player, the floor at
/// `floor`), each where the self-test placed it (`crate::phone_range::Piece::spot`: so far behind
/// and to the right), as boxes about its size (the CI has no game files: a hitching rail 2 m wide and
/// 1 m high, a half wall 2 by 1.2 m, a table 1.4 by 0.8 by 0.8 m, a low wall 1.2 m wide and 0.45 m
/// high).
fn obstacle_boxes(at: V3, away: [f32; 2], floor: f32) -> Vec<(V3, V3)> {
    use crate::phone_range::Piece;
    let u = ragdoll_core::np_body::UNITS;
    let right = [away[1], -away[0]];
    // Each piece's solids: (along the way, aside, depth, width, from, to) in metres about its spot.
    // The railing is a hitching rail: a bar from 0.75 to 1 m up on two posts, open under it (a body
    // lies under it and can stand with the bar through it: Patrick's 18:52 clip).
    let solids = |piece: Piece| -> Vec<(f32, f32, f32, f32, f32, f32)> {
        match piece {
            Piece::Railing => vec![
                (0.0, 0.0, 0.1, 2.0, 0.75, 1.0),
                (0.0, -0.95, 0.1, 0.1, 0.0, 0.75),
                (0.0, 0.95, 0.1, 0.1, 0.0, 0.75),
            ],
            Piece::HalfWall => vec![(0.0, 0.0, 0.25, 2.0, 0.0, 1.2)],
            Piece::Table => vec![(0.0, 0.0, 0.8, 1.4, 0.0, 0.8)],
            Piece::Low => vec![(0.0, 0.0, 0.4, 1.2, 0.0, 0.45)],
        }
    };
    Piece::ALL
        .iter()
        .flat_map(|&piece| solids(piece).into_iter().map(move |s| (piece, s)))
        .map(|(piece, (along, aside, depth, width, from, height))| {
            let (behind, side) = piece.spot();
            let (behind, side) = (behind + along, side + aside);
            let c = [
                at[0] + (away[0] * behind + right[0] * side) * u,
                at[1] + (away[1] * behind + right[1] * side) * u,
            ];
            let corner = |a: f32, r: f32| {
                [
                    c[0] + (away[0] * a + right[0] * r) * u,
                    c[1] + (away[1] * a + right[1] * r) * u,
                ]
            };
            let cs = [
                corner(-depth / 2.0, -width / 2.0),
                corner(depth / 2.0, -width / 2.0),
                corner(-depth / 2.0, width / 2.0),
                corner(depth / 2.0, width / 2.0),
            ];
            let lo = [
                cs.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min),
                cs.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min),
                if from > 0.0 {
                    floor + from * u
                } else {
                    floor - 20.0
                },
            ];
            let hi = [
                cs.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max),
                cs.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max),
                floor + height * u,
            ];
            (lo, hi)
        })
        .collect()
}

/// A recorded scenario acted by the self-test's plan of its name (`physics_selftest::PLANS`): which
/// of its acts is next, the wait under way, the hits made, and whether the kill is now.
struct PlanRun {
    acts: &'static [crate::physics_selftest::Act],
    next: usize,
    until: Option<f32>,
    hits: usize,
    from: usize,
    kill: bool,
}

impl PlanRun {
    /// The plan for `s` (none for a synthetic scenario, or one whose hits and kill are not the
    /// plan's: its frames as recorded).
    fn of(s: &Scenario) -> Option<PlanRun> {
        use crate::physics_selftest::Act;
        let plan = crate::physics_selftest::PLANS
            .iter()
            .find(|p| p.name == s.name)?;
        let hits = plan
            .acts
            .iter()
            .filter(|a| matches!(a, Act::Hit(..)))
            .count();
        let kills = plan.acts.iter().any(|a| matches!(a, Act::Kill));
        (hits == s.hits.len() && kills == s.kill.is_some() && !s.hits.is_empty()).then(|| PlanRun {
            acts: plan.acts,
            next: 0,
            until: None,
            hits: 0,
            from: s.hits[0].0,
            kill: false,
        })
    }

    /// Frame `i` (`t` s in; New Physics' watch last frame: down, rising): the recorded hits
    /// (their indices) the plan makes now; [`PlanRun::kill`] set if it kills now.
    fn step(&mut self, i: usize, t: f32, (down, rising): (bool, bool)) -> Vec<usize> {
        use crate::physics_selftest::Act;
        let mut made = Vec::new();
        self.kill = false;
        // From the frame its first hit was recorded at (the self-test's first acting frame).
        if i < self.from {
            return made;
        }
        while let Some(act) = self.acts.get(self.next) {
            let done = match *act {
                Act::Hit(..) => {
                    made.push(self.hits);
                    self.hits += 1;
                    true
                }
                Act::Wait(w) => {
                    let until = *self.until.get_or_insert(t + w);
                    t >= until - 1e-4
                }
                Act::UntilDown(most) => down || t >= most,
                Act::UntilRising(most) => rising || t >= most,
                Act::Kill => {
                    self.kill = true;
                    true
                }
            };
            if !done {
                break;
            }
            self.until = None;
            self.next += 1;
        }
        made
    }
}

/// `s` run: its checks' lines and whether every one that counts here passed.
fn replay(s: &Scenario) -> (Vec<String>, bool) {
    let _one = crate::active_ragdoll::tests::SERIAL
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    let mut f = Fixture::new(
        rig_fixture::fnv_skeleton(),
        Ground {
            collision: Some(0.0),
            navmesh: -8.0,
        },
    );
    f.make_character();
    crate::active_ragdoll::clear();
    crate::knockdown::clear();
    set_keep_down(true);
    let was = crate::gunplay::tuning();
    crate::gunplay::set_thread_tuning(Some(crate::gunplay::Tuning {
        new_physics: true,
        ..was
    }));
    // A human NPC (its base form an NPC's), with a ragdoll controller its corpse can be held by.
    f.e.mem.set_u32(ACTOR + 0x20, FAKE_BASE);
    f.e.mem.set_u8(FAKE_BASE + 4, 0x2a);
    f.e.mem.set_f32(FAKE_BASE + 0x1f8, 0.5);
    f.e.mem.set_u32(ACTOR + 0xac, FAKE_CONTROLLER);
    // The ground: the fixture's floor, tilted as the replay's, met by every cast.
    let at = f.reference();
    rig_fixture::SLOPE.with(|c| c.set(Some([at[0], at[1], s.slope[0], s.slope[1]])));
    // The ground as cast in the game (its grid) where the replay has it, else its bumps.
    let grid = s.grid.len() == 25;
    rig_fixture::GRID.with(|g| *g.borrow_mut() = grid.then(|| ([at[0], at[1]], s.grid.clone())));
    rig_fixture::BUMPS.with(|c| {
        c.set((s.bumps[0] > 0.0 && !grid).then_some([at[0], at[1], s.bumps[0], s.bumps[1]]));
    });
    let boxes = if s.obstacles {
        obstacle_boxes(at, away(s), rig_fixture::floor_at(at).unwrap_or(0.0))
    } else {
        Vec::new()
    };
    rig_fixture::WORLD.with(|w| *w.borrow_mut() = Some(boxes));
    // A hand-over to the game's ragdoll, should one come: answered as the game would.
    f.e.register_double(0x008c_7aa0, |_, _| 0u32.into_ret());
    f.e.register_double(0x0088_45a0, |_, _| 1u32.into_ret());
    f.e.register_double(crate::hit_force::KNOCK_EXPLOSION, |e, a| {
        e.mem.set_u8(a[0] + 0x13c, 2);
        0u32.into_ret()
    });
    crate::delirium_stand_in::set_on(true);
    let havok_before = to_havok(ACTOR);
    let body_nodes: Vec<usize> = model()
        .bodies
        .iter()
        .map(|b| f.nodes.iter().position(|n| n.name == b.node).unwrap())
        .collect();
    let root = f.at[0];
    f.animate();
    let keyframe = |f: &mut Fixture| {
        for (node, body) in crate::knockdown::tests_bodies(&mut f.e, ACTOR) {
            let (r, t) = f.world_of(node);
            rig_fixture::write3(&mut f.e, body + 0x120, scale(t, 1.0 / rig_fixture::HK));
            let q = ragdoll_core::active::qfrom_m(&r);
            for (i, x) in [q[1], q[2], q[3], q[0]].into_iter().enumerate() {
                f.e.mem.set_f32(body + 0x160 + 4 * i as u32, x);
            }
        }
    };
    keyframe(&mut f);
    assert!(claim(&mut f.e, ACTOR), "{}: not claimed", s.name);
    let floor = rig_fixture::floor_at(f.reference()).unwrap_or(0.0);
    let anim: Vec<(M3, V3)> = body_nodes.iter().map(|&i| f.world_of(f.at[i])).collect();
    let standing = if s.standing > 0.0 {
        s.standing
    } else {
        physics_checks::stance(&anim, floor).map_or(67.0, |p| p.0)
    };
    let mut frames = Vec::with_capacity(s.dt.len());
    let mut died = false;
    // A PC run's scenario is acted as the self-test's own plan acts it (its waits, until it is
    // down, until it rises), its hits as recorded: each hit and the kill land where they did in
    // the fall and the rise, whenever the fall and the rise come here (at the PC's frames, a hit
    // meant mid-rise came after this rise was over, a kill meant mid-rise killed it standing).
    let mut plan = PlanRun::of(s);
    let mut seen = (false, false);
    let mut t = 0.0;
    for (i, &dt) in s.dt.iter().enumerate() {
        t += dt;
        f.e.mem.set_f32(0x011d_ea30, dt);
        main_thread(&mut f.e);
        let reference = f.reference();
        rig_fixture::write3(&mut f.e, root + rig_fixture::LOCAL_TRANSLATION, reference);
        f.animate();
        if !died {
            keyframe(&mut f);
        }
        let mut struck = 0.0f32;
        let hits_now: Vec<&(usize, String, f32, V3)> = match plan.as_mut() {
            Some(p) => p.step(i, t, seen).iter().map(|&k| &s.hits[k]).collect(),
            None => s.hits.iter().filter(|h| h.0 == i).collect(),
        };
        for (_, body, p, dir) in hits_now {
            let b = model().body(body).unwrap_or(model().root);
            let point = f.world_of(f.at[body_nodes[b]]).1;
            // As the game's self-test (and a bullet) does: New Physics takes the actor for the hit
            // (again, once it let it go to its animation), then the hit.
            assert!(
                claim(&mut f.e, ACTOR),
                "{}: not claimed for the hit at {t:.2} s",
                s.name
            );
            hit_shot(&mut f.e, ACTOR, *p, point, *dir, false);
            struck = struck.max(*p);
        }
        let kill_now = match plan.as_mut() {
            Some(p) => p.kill,
            None => s.kill == Some(i),
        };
        if kill_now && !died {
            died = true;
            f.e.mem.set_u32(ACTOR + 0x108, 1);
        }
        crate::active_ragdoll::apply(&mut f.e);
        crate::active_ragdoll::read_drawn(&mut f.e);
        let p = watch(ACTOR);
        seen = (
            p.as_ref().is_some_and(|p| p.down),
            p.as_ref().is_some_and(|p| p.down && p.rise),
        );
        let drawn = p.as_ref().map(|p| p.drawn.clone()).unwrap_or_default();
        let through = crate::physics_selftest::torso_crossed(&mut f.e, &drawn);
        let shown = crate::new_physics::shown_pose(&mut f.e, ACTOR);
        frames.push(Frame {
            t,
            dt,
            ground: drawn
                .iter()
                .map(|b| rig_fixture::floor_at(b.1).unwrap_or(floor))
                .collect(),
            drawn,
            hit: struck,
            rising: p.as_ref().is_some_and(|p| p.down && p.rise),
            down: p.as_ref().is_some_and(|p| p.down),
            through,
            floor: rig_fixture::floor_at(f.reference()).unwrap_or(floor),
            owner: p.as_ref().map_or("animation", |p| p.owner),
            havok: p.as_ref().is_some_and(|p| p.handing.is_some()),
            wall: p.as_ref().map_or(0.0, |p| p.wall_most),
            floor_load: p.as_ref().map_or(0.0, |p| p.floor_most),
            hands: p.as_ref().map_or(0.0, |p| p.hands_most),
            dead: died,
            shown,
            root: f.reference(),
        });
    }
    // Who had it, each change (with the pelvis over the floor): the run's story, beside its lines.
    let mut last = String::new();
    for f in &frames {
        let rising = if f.rising { " (rising)" } else { "" };
        let tag = format!("{}{rising}", f.owner);
        if tag != last {
            let up = physics_checks::stance(&f.drawn, f.floor).map_or(-1.0, |p| p.0);
            println!("  {}: {:.2} s {tag}, the pelvis {up:.0} u up", s.name, f.t);
            last = tag;
        }
    }
    crate::delirium_stand_in::set_on(false);
    // Nothing of this run left for the next test at the fixture's address (an actor New Physics
    // still had, its drawn pose written into the next fixture's nodes by its hook).
    crate::active_ragdoll::clear();
    rig_fixture::SLOPE.with(|c| c.set(None));
    rig_fixture::BUMPS.with(|c| c.set(None));
    rig_fixture::GRID.with(|g| *g.borrow_mut() = None);
    rig_fixture::WORLD.with(|w| *w.borrow_mut() = None);
    crate::gunplay::set_thread_tuning(None);
    let mut expect = s.expect();
    expect.standing = standing;
    let checks = physics_checks::judge(&frames, &expect, to_havok(ACTOR) - havok_before, None);
    physics_checks::lines(&s.name, &checks, false)
}

/// Every scenario of `scenarios` run, its lines printed; the failures not on `known` (as
/// [`KNOWN_OPEN`]: `scenario: check`), and those on it that passed.
fn run_all(scenarios: &[Scenario], known: &[(&str, &str)]) -> (Vec<String>, Vec<String>) {
    let (mut failed, mut fixed) = (Vec::new(), Vec::new());
    for s in scenarios {
        let (lines, _) = replay(s);
        for l in &lines {
            println!("{l}");
            let known = known
                .iter()
                .any(|(sc, c)| *sc == s.name && l.contains(&format!("{sc}: {c} (")));
            if l.starts_with("FAIL") && !known {
                failed.push(l.clone());
            }
            if l.starts_with("PASS") && known {
                fixed.push(l.clone());
            }
        }
    }
    (failed, fixed)
}

/// The self-test's scenarios, synthetic, over the stand-in: every check of the integration's own
/// passes (no snap at the end of a rise, no pose jumps, no launch, no joint past its limit while
/// down, never under the ground under each body, no limb stretched, no light hit downing it, never
/// down again of its own, never a stiff body sliding, every rise with its hands planted, never the
/// game's ragdoll, the AI has it back, a corpse Delirium's).
#[test]
fn replay_the_selftest_scenarios_over_the_stand_in() {
    let (failed, fixed) = run_all(&physics_replay::synthetic(), KNOWN_OPEN);
    assert!(failed.is_empty(), "failed: {failed:#?}");
    assert!(fixed.is_empty(), "fixed, take off KNOWN_OPEN: {fixed:#?}");
}

/// Patrick's PC run on 5f52c0e (the game's self-test with Delirium; `replays/pc-5f52c0e.txt`: its
/// hits, slopes, bumps and lengths), run again over the stand-in: what failed there for the
/// integration's own reasons (the refusals and retakes, the shoulders drawn off FNV's skeleton,
/// a rise given up standing, the corpse after the retakes) fails here too.
#[test]
fn replay_patricks_pc_run_on_5f52c0e() {
    let scenarios = physics_replay::parse(include_str!("replays/pc-5f52c0e.txt")).unwrap();
    assert_eq!(scenarios.len(), 11);
    let (failed, fixed) = run_all(&scenarios, KNOWN_OPEN_PC_5F52C0E);
    assert!(failed.is_empty(), "failed: {failed:#?}");
    assert!(fixed.is_empty(), "fixed, take off KNOWN_OPEN: {fixed:#?}");
}

/// Open over Patrick's PC run on 8a9b4a4 (`replays/pc-8a9b4a4.txt`), each reported to him: the
/// face-down rise's thighs and its hands lying ([`FACE_DOWN`]).
const KNOWN_OPEN_PC_8A9B4A4: &[(&str, &str)] = &[(FACE_DOWN, HANDS), (FACE_DOWN, RISING_JOINTS)];

/// Patrick's PC run on 8a9b4a4 (the game's self-test with Delirium; `replays/pc-8a9b4a4.txt`: its
/// hits, slopes, the trench's ground as cast under the body and its lengths), run again over the
/// stand-in, each scenario acted by its plan: what failed there for the integration's own reasons
/// (walls found in the floor under a lying body's feet and hands and step edges on a smooth bank,
/// each solid in Delirium's world; Delirium's own stagger downing it after a light hit; the first
/// rise given up while a hand was still on its way down) fails here too.
#[test]
fn replay_patricks_pc_run_on_8a9b4a4() {
    let scenarios = physics_replay::parse(include_str!("replays/pc-8a9b4a4.txt")).unwrap();
    assert_eq!(scenarios.len(), 11);
    let (failed, fixed) = run_all(&scenarios, KNOWN_OPEN_PC_8A9B4A4);
    assert!(failed.is_empty(), "failed: {failed:#?}");
    assert!(fixed.is_empty(), "fixed, take off KNOWN_OPEN: {fixed:#?}");
}

/// Open over Patrick's PC run on fcb591c (`replays/pc-fcb591c.txt`), each reported to him: the
/// face-down rise's thighs and its hands lying ([`FACE_DOWN`]).
const KNOWN_OPEN_PC_FCB591C: &[(&str, &str)] = &[(FACE_DOWN, HANDS), (FACE_DOWN, RISING_JOINTS)];

/// Patrick's PC run on fcb591c (the game's self-test with Delirium; `replays/pc-fcb591c.txt`: its
/// hits, slopes, the trench's ground as cast and its lengths), run again over the stand-in, each
/// scenario acted by its plan, on clear ground as the self-test now acts its flat scenarios
/// (`physics_selftest::FLAT_CLEAR`); that run's knockdowns stood (Delirium's shot told the actor's
/// full health) and fail here without the knockdown's own health. The range's obstacles it stood
/// by are the next test's: the stand-in tips over its feet as one piece and cannot come down over
/// a railing as a body does.
#[test]
fn replay_patricks_pc_run_on_fcb591c() {
    let mut scenarios = physics_replay::parse(include_str!("replays/pc-fcb591c.txt")).unwrap();
    assert_eq!(scenarios.len(), 11);
    for s in &mut scenarios {
        s.obstacles = false;
    }
    let (failed, fixed) = run_all(&scenarios, KNOWN_OPEN_PC_FCB591C);
    assert!(failed.is_empty(), "failed: {failed:#?}");
    assert!(fixed.is_empty(), "fixed, take off KNOWN_OPEN: {fixed:#?}");
}

/// Patrick's PC run on fcb591c's flat scenarios by the phone range's obstacles as they stood (a
/// railing a metre behind the target, a low wall, a half wall and a table): bodies thrown back
/// over them are never shoved by the walls Delirium is given (at most 20 kN against a wall, no
/// bone over 15 units a frame; before, each wall's square reached over the railing and stayed
/// behind it: 62 and 116 kN, 60 units into the ground on the PC).
#[test]
fn the_range_obstacles_never_shove_the_body() {
    let scenarios = physics_replay::parse(include_str!("replays/pc-fcb591c.txt")).unwrap();
    let mut failed = Vec::new();
    for s in scenarios.iter().filter(|s| s.obstacles) {
        let (lines, _) = replay(s);
        for l in &lines {
            println!("{l}");
        }
        let jumps = lines
            .iter()
            .find(|l| l.contains(&format!("{}: no pose jumps (", s.name)));
        if !jumps.is_some_and(|l| l.starts_with("PASS")) {
            failed.push(format!("{}: {jumps:?}", s.name));
        }
        let wall = lines
            .iter()
            .find(|l| l.contains(&format!("{}: no launch (", s.name)))
            .and_then(|l| l.split("a wall at most ").nth(1))
            .and_then(|r| r.split(' ').next())
            .and_then(|n| n.parse::<f32>().ok());
        if !wall.is_some_and(|w| w <= 20000.0) {
            failed.push(format!("{}: a wall at most {wall:?} N", s.name));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Open over Patrick's PC run on 8c17bf8 (`replays/pc-8c17bf8.txt`), each reported to him: the
/// face-down rise's thighs and its hands lying ([`FACE_DOWN`]).
/// `downed-face-down` (its rise from lying flat on its front sat up and was given up three times)
/// stands since Delirium's pose lying is drawn out of the ground (`delirium_np::lift_out`).
const KNOWN_OPEN_PC_8C17BF8: &[(&str, &str)] = &[(FACE_DOWN, HANDS), (FACE_DOWN, RISING_JOINTS)];

/// Patrick's PC run on 8c17bf8 (the game's self-test with Delirium, its flat scenarios on clear
/// ground; `replays/pc-8c17bf8.txt`), run again over the stand-in, each scenario acted by its
/// plan.
#[test]
fn replay_patricks_pc_run_on_8c17bf8() {
    let scenarios = physics_replay::parse(include_str!("replays/pc-8c17bf8.txt")).unwrap();
    assert_eq!(scenarios.len(), 11);
    let (failed, fixed) = run_all(&scenarios, KNOWN_OPEN_PC_8C17BF8);
    assert!(failed.is_empty(), "failed: {failed:#?}");
    assert!(fixed.is_empty(), "fixed, take off KNOWN_OPEN: {fixed:#?}");
}

/// A replay recorded by the game's self-test (`NV_PHYSICS_REPLAY`, a file; nothing to do without
/// one).
#[test]
fn replay_from_the_file() {
    let Some(path) = std::env::var_os("NV_PHYSICS_REPLAY") else {
        return;
    };
    let text = std::fs::read_to_string(&path).unwrap();
    let scenarios = physics_replay::parse(&text).unwrap();
    let (failed, _) = run_all(&scenarios, KNOWN_OPEN);
    assert!(failed.is_empty(), "failed: {failed:#?}");
}

/// Patrick's 10:23 clip on b8aa23e: Delirium's body lying sunk into the rail pit's rocks (the
/// pelvis 12 to 18 units under), New Physics' bodies put on it reading 89 kN on the hands and
/// 122 kN on the seat, its rise begun from inside the ground. Over a stand-in that lies 0.2 m
/// (14 units) into the ground, the knockdowns on open ground are drawn out of it (never more
/// than 5 units under, as every other scenario), and every other check holds: each still stands,
/// never down again of its own (before: 10.8 units under, the body drawn in the ground).
#[test]
fn a_body_lying_sunk_into_the_ground_is_drawn_out_of_it() {
    let names = ["amr-standing", "rise-knockdown", "heavy-rises"];
    let scenarios: Vec<Scenario> = physics_replay::synthetic()
        .into_iter()
        .filter(|s| names.contains(&s.name.as_str()))
        .collect();
    assert_eq!(scenarios.len(), names.len());
    crate::delirium_stand_in::set_sink(0.2);
    // Each lying on Delirium, its hands read as [`KNOWN_OPEN`]'s rise-knockdown's (11.7 to 12.5
    // kN).
    let known = [
        ("amr-standing", HANDS),
        (RISE_KNOCKDOWN, HANDS),
        ("heavy-rises", HANDS),
    ];
    let (failed, _) = run_all(&scenarios, &known);
    crate::delirium_stand_in::set_sink(0.0);
    assert!(failed.is_empty(), "failed: {failed:#?}");
}
