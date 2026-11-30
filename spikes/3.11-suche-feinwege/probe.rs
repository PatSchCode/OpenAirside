//! Exploratory measurements for 3.11. Run as a temporary Cargo example in
//! openairside-core (see README). Rust and the repository's locked dependencies
//! are required. Tested on Linux. Exit 0 on success, nonzero on an invalid probe.
//! Fixed fixture and seed, no writes by the probe. Timings vary by machine.

use std::hint::black_box;
use std::time::Instant;

use openairside_core::build::TargetError;
use openairside_core::build::access::AccessProfile;
use openairside_core::build::grid::WALL;
use openairside_core::build::target::{MAX_TARGETS, Target};
use openairside_core::geometry::{CellPos, MapSize};
use openairside_core::scenario::reference_terminal;
use openairside_core::wayfinding::Wayfinding;
use openairside_core::wayfinding::flowfield::{ARRIVED, DIRS, FieldSet};

const EDGE: u16 = 256;
const PEOPLE: usize = 10_000;
const DIRECTIONS: [u8; 4] = [0, 2, 4, 6];
const ROOM: u16 = 8;
const EMPTY: u8 = u8::MAX;
const STAFF_GROUPS: usize = 16;

fn time_batch(label: &str, mut run: impl FnMut()) {
    let mut samples = Vec::new();
    for iteration in 0..100 {
        let start = Instant::now();
        run();
        if iteration > 4 {
            samples.push(start.elapsed().as_secs_f64() * 1000.0);
        }
    }
    samples.sort_by(f64::total_cmp);
    let p99 = (samples.len() * 99).div_ceil(100) - 1;
    println!(
        "{label}: median {:.3} ms, p99 {:.3} ms / {PEOPLE} requests",
        samples[samples.len() / 2],
        samples[p99],
    );
}

// Try a legal, different branch once. The probe follows that branch for one
// step and returns to the junction before following the shared field.
fn scout(fields: &FieldSet, target: u8, pos: CellPos, phase: usize) -> Option<CellPos> {
    let guided = fields.dir(target, pos);
    (0..DIRECTIONS.len()).find_map(|i| {
        let direction = DIRECTIONS[(phase + i) % DIRECTIONS.len()];
        if direction == guided {
            return None;
        }
        let next = fields.step_target(target, pos, direction)?;
        (fields.step_target(target, next, (direction + 4) % 8) == Some(pos)).then_some(next)
    })
}

fn walk(fields: &FieldSet, target: u8, mut pos: CellPos) -> usize {
    for steps in 0..1000 {
        let direction = fields.dir(target, pos);
        if direction == ARRIVED {
            return steps;
        }
        assert!(direction <= 9, "shared guide has no route");
        pos = fields
            .step_target(target, pos, direction)
            .expect("shared guide chose an invalid step");
    }
    panic!("shared guide did not reach the target");
}

fn index(origin: CellPos, pos: CellPos) -> Option<usize> {
    let x = pos.x.checked_sub(origin.x)?;
    let y = pos.y.checked_sub(origin.y)?;
    (pos.floor == origin.floor && x < ROOM && y < ROOM).then(|| usize::from(y * ROOM + x))
}

fn fine_field(fields: &FieldSet, target: u8, origin: CellPos, goal: CellPos) -> [u8; 64] {
    let mut steps = [EMPTY; 64];
    let mut queue = std::collections::VecDeque::from([goal]);
    steps[index(origin, goal).unwrap()] = ARRIVED;
    while let Some(pos) = queue.pop_front() {
        for reverse in DIRECTIONS {
            let (dx, dy) = DIRS[usize::from(reverse)];
            let (Ok(x), Ok(y)) = (
                u16::try_from(i32::from(pos.x) + dx),
                u16::try_from(i32::from(pos.y) + dy),
            ) else {
                continue;
            };
            let previous = CellPos {
                x,
                y,
                floor: pos.floor,
            };
            let Some(slot) = index(origin, previous) else {
                continue;
            };
            let direction = (reverse + 4) % 8;
            if steps[slot] == EMPTY && fields.step_target(target, previous, direction) == Some(pos)
            {
                steps[slot] = direction;
                queue.push_back(previous);
            }
        }
    }
    steps
}

fn main() {
    let map = MapSize::new(512, 512).unwrap();
    let mut world = reference_terminal(map, EDGE, 17, PEOPLE as u32, 2026).unwrap();
    let base = world.build().targets().len();
    assert_eq!(base, 36);

    let prototype = world.build().targets()[0].cells[0];
    let inputs = Wayfinding::input(world.build_mut());
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    let compute = |input: &_| {
        let mut samples = Vec::new();
        let mut field = None;
        for _ in 0..3 {
            drop(field.take());
            let start = Instant::now();
            field = Some(pool.install(|| FieldSet::compute(input, 1)));
            samples.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        samples.sort_by(f64::total_cmp);
        let result = field.unwrap();
        assert_eq!(result.bytes(), result.cells() * result.targets());
        println!(
            "{} targets: {} cells, {} direction bytes, {:.3} ms median",
            result.targets(),
            result.cells(),
            result.bytes(),
            samples[1],
        );
        result
    };
    drop(compute(&inputs.main));

    let mut candidates = Vec::new();
    for y in 128..384 {
        for x in 128..384 {
            let cell = CellPos {
                x,
                y,
                floor: prototype.floor,
            };
            if world
                .build()
                .grid()
                .cell(cell)
                .is_some_and(|c| c.flags & WALL == 0)
            {
                candidates.push(cell);
            }
        }
    }
    let cells: Vec<_> = candidates.iter().step_by(61).copied().collect();
    for i in 0..MAX_TARGETS - base {
        let target =
            Target::passengers(vec![cells[i % cells.len()]]).with_profile(AccessProfile::Staff);
        assert_eq!(
            usize::from(world.build_mut().add_target(target).unwrap()),
            base + i
        );
        if i + 1 == STAFF_GROUPS {
            drop(compute(&Wayfinding::input(world.build()).main));
        }
    }
    assert!(matches!(
        world
            .build_mut()
            .add_target(Target::passengers(vec![prototype])),
        Err(TargetError::TooMany)
    ));
    drop(compute(&Wayfinding::input(world.build()).main));

    let fields = FieldSet::compute(&inputs.main, 1);
    let target = 0;
    let origin = candidates
        .iter()
        .step_by(53)
        .copied()
        .find(|pos| {
            let Some(x) = pos.x.checked_add(ROOM - 1) else {
                return false;
            };
            let Some(y) = pos.y.checked_add(ROOM - 1) else {
                return false;
            };
            let goal = CellPos {
                x,
                y,
                floor: pos.floor,
            };
            let field = fine_field(&fields, target, *pos, goal);
            field.iter().all(|step| *step != EMPTY)
                && fields
                    .path_cost(target, *pos)
                    .is_some_and(|cost| cost > 100)
        })
        .expect("a connected local room is needed");

    let positions: Vec<_> = (0..64)
        .map(|i| CellPos {
            x: origin.x + i % ROOM,
            y: origin.y + i / ROOM,
            floor: origin.floor,
        })
        .collect();
    let goal = positions[63];
    let fine = fine_field(&fields, target, origin, goal);
    for &start in &positions {
        let mut current = start;
        let mut steps = 0;
        while current != goal {
            let direction = fine[index(origin, current).unwrap()];
            assert!(direction < 8 && steps < 64);
            current = fields.step_target(target, current, direction).unwrap();
            steps += 1;
        }
    }

    let mut arrivals = 0;
    let mut extra_steps = 0;
    for (i, &pos) in positions.iter().enumerate() {
        if let Some(detour) = scout(&fields, target, pos, i) {
            assert!(detour != pos);
            extra_steps += 2;
            arrivals += usize::from(walk(&fields, target, pos) > 0);
        }
    }
    assert_eq!(arrivals, positions.len());
    println!("scouting: {arrivals} starting cells, {extra_steps} extra round-trip steps");

    time_batch("shared direction", || {
        for i in 0..PEOPLE {
            black_box(fields.dir(target, positions[i % positions.len()]));
        }
    });
    time_batch("scouting decision", || {
        for i in 0..PEOPLE {
            black_box(scout(&fields, target, positions[i % positions.len()], i));
        }
    });
    time_batch("shared local direction + legal step", || {
        for i in 0..PEOPLE {
            let pos = positions[i % 63];
            let direction = fine[index(origin, pos).unwrap()];
            black_box(fields.step_target(target, pos, direction));
        }
    });
    let start = Instant::now();
    for _ in 0..PEOPLE {
        black_box(fine_field(&fields, target, origin, goal));
    }
    println!(
        "local field build: {:.3} us on average, 64 direction bytes per local destination",
        start.elapsed().as_secs_f64() * 1e6 / PEOPLE as f64,
    );
}
