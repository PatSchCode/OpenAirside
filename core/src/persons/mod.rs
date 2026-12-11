//! Module "Personen" (ADR-039): persons with their hot fields, movement
//! along the flow fields and the choice of the next target, with their part
//! of the save game, the checks of a loaded state and their contribution to
//! the state hash.
//!
//! Persons keep their hot fields in one small record each and move in two
//! phases (ADR-010): phase 1 computes every person from the state of the
//! previous tick, phase 2 computes commutative counts. The module reads the
//! modules "Welt & Bau" (walkable cells, number of targets, orders and
//! delivery points) and "Wegfindung" (flow fields). Construction workers
//! (`workers`, ADR-045) are persons of their own kind.

mod station;
pub mod workers;
use station::{Phase, StationIndex};

#[cfg(test)]
mod station_tests;

use rayon::ThreadPool;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::build::Build;
use crate::build::access::AccessProfile;
use crate::build::grid::{FLOORS, GROUND_INDEX, floor_index};
use crate::build::target::{TerminalStation, TerminalStationKind};
use crate::geometry::{CellPos, MapSize};
use crate::hash::StateHasher;
use crate::internal::InternalEvents;
use crate::pool::{Kind, Pool};
use crate::wayfinding::Fields;
use crate::wayfinding::flowfield::{ARRIVED, DIRS, DOWN, FieldSet, UNREACHABLE, UP};
use workers::{GROUP_WORKER, Worker, WorkerContext};

/// Walking speed in cells per tick: 0.3 cells per game second, the guide
/// value of ADR-020 (a 300 m walk takes about 8 game minutes).
pub const WALK_SPEED: f32 = 0.1;
pub(crate) const DIAGONAL: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Most persons a world holds; the debug command `spawnPersons` stops
/// there, and a save game with more is rejected (S-5).
pub const MAX_PERSONS: usize = 200_000;
/// S-1 group for a passenger travelling from entrance to gate (ADR-048).
pub const GROUP_DEPARTING: u8 = 1;
/// S-1 group for a passenger travelling from gate to exit (ADR-048).
pub const GROUP_ARRIVING: u8 = 2;
/// State of a routed passenger while it has further terminal stations.
pub const PASSENGER_TRAVELLING: u8 = 0;
/// State of a routed passenger waiting for a terminal station to serve it.
pub const PASSENGER_WAITING: u8 = 1;
/// State of a passenger that completed its terminal route.
pub const PASSENGER_COMPLETE: u8 = 2;

/// Derived station telemetry of the current tick. It is intentionally not
/// part of the simulation state: queue length is derived from persons and
/// the served count resets at every tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StationTelemetry {
    /// Target owned by the station.
    pub target: u8,
    /// Passengers served during the latest simulation tick.
    pub served: u16,
}

/// Hot fields of one person, needed in every tick; stored as they are in a
/// save game.
// TODO(fahrplan-ref: 5.4): stored passenger needs and patience (ADR-051);
// decide thresholds and visible reactions before implementation.
// TODO(fahrplan-ref: 3.2): tickets and other cold fields of passengers and staff.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct Person {
    x: u16,
    y: u16,
    floor: i8,
    /// Step towards the target: direction 0 … 9, `ARRIVED` or `UNREACHABLE`.
    heading: u8,
    target: u8,
    /// Share of the current step already walked, 0 … 1.
    progress: f32,
    /// State of the generator that picks the next target.
    rng: u32,
    /// Visible group of this person. `0` remains the neutral debug person;
    /// passenger groups start with step 3.2 (ADR-048).
    group: u8,
    /// State within [`Self::group`]. The neutral debug person uses `0`.
    state: u8,
    /// Non-zero order assigned when a passenger joins a station queue.
    /// It is persisted so service remains FIFO across a save/load cycle.
    queue_order: u32,
    /// Ticks spent in the current station queue; reset when service moves
    /// the passenger to the next station.
    wait_ticks: u32,
    phase: Phase,
    /// Original spawn cell; unknown for persons migrated from format 7.
    origin: Option<CellPos>,
}

/// Exact postcard representation of a person in world format 7.
#[derive(Deserialize)]
pub(crate) struct PersonV7 {
    x: u16,
    y: u16,
    floor: i8,
    heading: u8,
    target: u8,
    progress: f32,
    rng: u32,
    group: u8,
    state: u8,
    queue_order: u32,
    wait_ticks: u32,
    phase: Phase,
}

impl From<PersonV7> for Person {
    fn from(p: PersonV7) -> Self {
        Self {
            x: p.x,
            y: p.y,
            floor: p.floor,
            heading: p.heading,
            target: p.target,
            progress: p.progress,
            rng: p.rng,
            group: p.group,
            state: p.state,
            queue_order: p.queue_order,
            wait_ticks: p.wait_ticks,
            phase: p.phase,
            origin: None,
        }
    }
}

/// What a loaded person is checked against.
pub(crate) struct PersonContext {
    map: MapSize,
    /// Number of targets, at least 1 (a person of a world without targets
    /// keeps target 0).
    targets: usize,
}

impl Kind for Person {
    const MAX: usize = MAX_PERSONS;
    const LIMIT: &'static str = "persons";
    const CHECK: &'static str = "person";
    type Context = PersonContext;

    fn is_valid(&self, context: &PersonContext) -> bool {
        let pos = self.pos();
        let heading_ok = self.heading <= DOWN || matches!(self.heading, ARRIVED | UNREACHABLE);
        context.map.contains(pos)
            && floor_index(pos.floor).is_some()
            && self.origin.is_none_or(|origin| {
                context.map.contains(origin) && floor_index(origin.floor).is_some()
            })
            && heading_ok
            && usize::from(self.target) < context.targets
            && (0.0..=1.0).contains(&self.progress)
    }

    fn hash_into(&self, hasher: &mut StateHasher) {
        hasher.u32(u32::from(self.x));
        hasher.u32(u32::from(self.y));
        hasher.bytes(&[self.floor.to_le_bytes()[0], self.heading, self.target]);
        hasher.f32(self.progress);
        hasher.u32(self.rng);
        hasher.bytes(&[self.group, self.state]);
        hasher.u32(self.queue_order);
        hasher.u32(self.wait_ticks);
        self.phase.hash_into(hasher);
        match self.origin {
            Some(origin) => {
                hasher.bytes(&[1, origin.floor.to_le_bytes()[0]]);
                hasher.u32(u32::from(origin.x));
                hasher.u32(u32::from(origin.y));
            }
            None => hasher.bytes(&[0]),
        }
    }
}

impl Person {
    fn pos(&self) -> CellPos {
        CellPos {
            x: self.x,
            y: self.y,
            floor: self.floor,
        }
    }

    fn view(&self) -> PersonView {
        let (dx, dy) = DIRS
            .get(usize::from(self.heading))
            .copied()
            .unwrap_or((0, 0));
        #[allow(clippy::cast_precision_loss)] // dx, dy are −1, 0 or 1
        let (dx, dy) = (dx as f32, dy as f32);
        PersonView {
            x: f32::from(self.x) + 0.5 + dx * self.progress,
            y: f32::from(self.y) + 0.5 + dy * self.progress,
            floor: self.floor,
            heading: self.heading,
            group: self.group,
            state: self.state,
        }
    }
}

/// Visible state of one person for the state buffer S-1: position in cells
/// with the share of the current step already walked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PersonView {
    /// Position east of the map origin in cells (cell centre = x + 0.5).
    pub x: f32,
    /// Position south of the map origin in cells.
    pub y: f32,
    /// Floor −2 … +2.
    pub floor: i8,
    /// Direction 0 … 9, `ARRIVED` or `UNREACHABLE` (see `flowfield`).
    pub heading: u8,
    /// Group of the person in S-1 (ADR-045): 0 undetermined (until 3.2),
    /// 9 construction worker.
    pub group: u8,
    /// State within the group; for construction workers a
    /// [`workers::WorkerState`].
    pub state: u8,
}

/// Internal snapshot input for aggregate flow queries; never sent individually.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FlowPerson {
    pub pos: CellPos,
    pub origin: Option<CellPos>,
    pub target: u8,
    pub waiting_ticks: u32,
}

/// State of the module: the persons, the second buffer of the step, the
/// construction workers and the count per floor.
#[derive(Default)]
pub struct Persons {
    pool: Pool<Person>,
    next: Vec<Person>,
    workers: Pool<Worker>,
    per_floor: [u32; FLOORS],
    station_telemetry: Vec<StationTelemetry>,
    station_index: StationIndex,
}

impl Persons {
    /// Visits active people in deterministic storage order for a frame snapshot.
    pub(crate) fn visit_flow(&self, mut visit: impl FnMut(FlowPerson)) {
        for person in self.pool.as_slice() {
            if person.state == PASSENGER_COMPLETE && person.group != 0 {
                continue;
            }
            visit(FlowPerson {
                pos: person.pos(),
                origin: person.origin,
                target: person.target,
                waiting_ticks: if person.phase.waiting() {
                    person.wait_ticks
                } else {
                    0
                },
            });
        }
    }
    /// Number of persons, construction workers included.
    #[must_use]
    pub fn len(&self) -> usize {
        self.pool.len() + self.workers.len()
    }

    /// `true` if there is no person.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Number of construction workers.
    #[must_use]
    pub fn workers(&self) -> usize {
        self.workers.len()
    }

    /// Complete per-station telemetry, aggregated once over the person pool.
    #[must_use]
    pub fn station_points(&self, build: &Build) -> Vec<crate::frame::TerminalStationPoint> {
        station::points(self.pool.as_slice(), build, &self.station_telemetry, None)
    }

    pub(crate) fn station_points_with_fields(
        &self,
        build: &Build,
        fields: &FieldSet,
    ) -> Vec<crate::frame::TerminalStationPoint> {
        station::points(
            self.pool.as_slice(),
            build,
            &self.station_telemetry,
            Some(fields),
        )
    }

    /// Waiting in the physical line, including travel to service; excludes backlog.
    #[must_use]
    pub fn queued_for(&self, target: u8) -> u32 {
        self.pool
            .as_slice()
            .iter()
            .filter(|p| {
                p.target == target && matches!(p.phase, Phase::Queue { .. } | Phase::ToService)
            })
            .count() as u32
    }

    /// Completions of service during the last simulation tick.
    #[must_use]
    pub fn served_last_tick(&self, target: u8) -> u16 {
        self.station_telemetry
            .iter()
            .find(|s| s.target == target)
            .map_or(0, |s| s.served)
    }

    /// Sum over the entire waiting population, including entry backlog.
    #[must_use]
    pub fn waiting_ticks_for(&self, target: u8) -> u64 {
        self.pool
            .as_slice()
            .iter()
            .filter(|p| {
                p.target == target
                    && matches!(
                        p.phase,
                        Phase::Backlog | Phase::Queue { .. } | Phase::ToService
                    )
            })
            .map(|p| u64::from(p.wait_ticks))
            .sum()
    }

    /// Calls `visit` with the visible state of every person in storage
    /// order, then of every construction worker.
    pub fn visit(&self, mut visit: impl FnMut(PersonView)) {
        for p in self.pool.as_slice() {
            visit(p.view());
        }
        for w in self.workers.as_slice() {
            let (dx, dy) = DIRS
                .get(usize::from(w.heading()))
                .copied()
                .unwrap_or((0, 0));
            #[allow(clippy::cast_precision_loss)] // dx, dy are −1, 0 or 1
            let (dx, dy) = (dx as f32, dy as f32);
            let pos = w.pos();
            visit(PersonView {
                x: f32::from(pos.x) + 0.5 + dx * w.progress(),
                y: f32::from(pos.y) + 0.5 + dy * w.progress(),
                floor: pos.floor,
                heading: w.heading(),
                group: GROUP_WORKER,
                state: w.state(),
            });
        }
    }

    /// Visible state of construction worker `index` with the object handle
    /// of its delivery point (tests and debug tables).
    #[must_use]
    pub fn worker(&self, index: usize) -> Option<(CellPos, u8, u32)> {
        self.workers
            .as_slice()
            .get(index)
            .map(|w| (w.pos(), w.state(), w.delivery()))
    }

    /// Persons per floor, index 0 = floor −2.
    #[must_use]
    pub fn per_floor(&self) -> [u32; FLOORS] {
        self.per_floor
    }

    /// Position of person `index` (construction workers not included), if
    /// it exists.
    #[must_use]
    pub fn position(&self, index: usize) -> Option<CellPos> {
        self.pool.as_slice().get(index).map(Person::pos)
    }

    /// `true` while persons are present, which blocks the night skip
    /// (META-08: no passenger in the terminal); completed passengers and
    /// construction workers do not count.
    #[must_use]
    pub fn has_active(&self) -> bool {
        self.pool
            .as_slice()
            .iter()
            .any(|person| person.state != PASSENGER_COMPLETE)
    }

    /// Adds one person on each of `cells` (cells a passenger may not stand
    /// on in `build` are skipped, and none beyond [`MAX_PERSONS`]), with a target
    /// and a generator state derived from `seed`.
    pub fn spawn(&mut self, build: &Build, cells: &[CellPos], seed: u64) {
        let mut rng = SplitMix64(seed ^ 0x5eed);
        let targets = build.targets().len().max(1) as u64;
        for &pos in cells {
            if !walkable_for_passengers(build, pos) {
                continue;
            }
            let state = u32::try_from(rng.next() >> 32).unwrap_or(1) | 1;
            self.pool.push(Person {
                x: pos.x,
                y: pos.y,
                floor: pos.floor,
                heading: UNREACHABLE,
                target: u8::try_from(rng.next() % targets).unwrap_or(0),
                progress: 0.0,
                rng: state,
                group: 0,
                state: 0,
                queue_order: 0,
                wait_ticks: 0,
                phase: Phase::None,
                origin: Some(pos),
            });
        }
        self.next.clone_from(self.pool.items_mut());
        self.count_per_floor_serial();
    }

    /// Adds passengers with a fixed first station. `group` must be an S-1
    /// passenger group; terminal scenarios use this instead of random goals.
    pub fn spawn_passengers(
        &mut self,
        build: &Build,
        cells: &[CellPos],
        group: u8,
        first_target: u8,
        seed: u64,
    ) -> Result<(), &'static str> {
        let station = build
            .stations()
            .iter()
            .find(|s| s.target == first_target)
            .ok_or("personStation")?;
        if !station::route_valid(group, station, build.stations()) {
            return Err("personRoute");
        }
        let mut rng = SplitMix64(seed ^ 0xa11ce);
        for &pos in cells {
            if !walkable_for_passengers(build, pos)
                || usize::from(first_target) >= build.targets().len()
            {
                continue;
            }
            self.pool.push(Person {
                x: pos.x,
                y: pos.y,
                floor: pos.floor,
                heading: UNREACHABLE,
                target: first_target,
                progress: 0.0,
                rng: u32::try_from(rng.next() >> 32).unwrap_or(1) | 1,
                group,
                state: PASSENGER_TRAVELLING,
                queue_order: 0,
                wait_ticks: 0,
                phase: Phase::Approach,
                origin: Some(pos),
            });
        }
        self.next.clone_from(self.pool.items_mut());
        self.count_per_floor_serial();
        Ok(())
    }

    /// Adds up to `count` persons on random cells of the ground floor that
    /// a passenger may stand on (debug command, META-15). Gives up on a person after 64
    /// cells that are not walkable and never exceeds [`MAX_PERSONS`].
    /// Returns the number of persons added.
    pub fn spawn_random(&mut self, build: &Build, count: u32, seed: u64) -> u32 {
        let wanted = usize::try_from(count)
            .unwrap_or(usize::MAX)
            .min(self.pool.room());
        let map = build.map();
        let mut rng = SplitMix64(seed);
        let mut cells = Vec::with_capacity(wanted);
        for _ in 0..wanted {
            for _ in 0..64 {
                let pos = CellPos {
                    x: u16::try_from(rng.next() % u64::from(map.width)).unwrap_or(0),
                    y: u16::try_from(rng.next() % u64::from(map.height)).unwrap_or(0),
                    floor: 0,
                };
                if walkable_for_passengers(build, pos) {
                    cells.push(pos);
                    break;
                }
            }
        }
        let before = self.pool.len();
        self.spawn(build, &cells, seed);
        u32::try_from(self.pool.len() - before).unwrap_or(u32::MAX)
    }

    /// Removes all persons (debug command); construction workers stay with
    /// their delivery points.
    pub fn clear(&mut self) {
        self.pool.clear();
        self.next.clear();
        self.station_index = StationIndex::default();
        self.station_telemetry.clear();
        self.count_per_floor_serial();
    }

    /// Sets every heading from `fields` (start of a session, after the
    /// fields were computed).
    pub(crate) fn resample_headings(&mut self, fields: &FieldSet) {
        for p in self.pool.items_mut() {
            if p.group != 0 && p.phase != Phase::Approach {
                continue;
            }
            p.heading = fields.dir(p.target, p.pos());
        }
    }

    /// Reacts to the internal events of the step: delivery points bring
    /// and take their construction workers (ADR-045). Runs in every step,
    /// also while the game is paused.
    pub(crate) fn react(&mut self, build: &Build, events: &InternalEvents) {
        let before = self.workers.len();
        workers::react(self.workers.items_mut(), build, events);
        if self.workers.len() != before {
            self.count_per_floor_serial();
        }
    }

    /// Simulation step of the module: phase 1 moves every person from the
    /// state of the previous tick along the main set of `fields`, the
    /// construction workers along their set (serially, ADR-045); phase 2
    /// computes commutative counts.
    pub(crate) fn advance(
        &mut self,
        build: &Build,
        fields: &Fields,
        pool: &ThreadPool,
        events: &mut InternalEvents,
    ) {
        let (main, targets) = (fields.main(), build.targets().len());
        let (persons, next) = (self.pool.items_mut(), &mut self.next);
        pool.install(|| {
            next.par_iter_mut()
                .zip(persons.par_iter())
                .for_each(|(out, cur)| *out = step_person(*cur, main, targets, build));
        });
        std::mem::swap(persons, next);
        station::advance(
            self.pool.items_mut(),
            &mut self.station_index,
            &mut self.station_telemetry,
            build,
            main,
        );
        workers::advance(self.workers.items_mut(), build, fields, events);
        let workers = u32::try_from(self.workers.len()).unwrap_or(u32::MAX);
        self.per_floor = pool.install(|| {
            self.pool
                .as_slice()
                .par_iter()
                .fold(
                    || [0u32; FLOORS],
                    |mut acc, p| {
                        if let Some(index) = floor_index(p.floor) {
                            acc[index] += 1;
                        }
                        acc
                    },
                )
                .reduce(|| [0u32; FLOORS], add_counts)
        });
        self.per_floor[GROUND_INDEX] += workers;
    }

    fn count_per_floor_serial(&mut self) {
        let mut counts = [0u32; FLOORS];
        for p in self.pool.as_slice() {
            if let Some(index) = floor_index(p.floor) {
                counts[index] += 1;
            }
        }
        counts[GROUND_INDEX] += u32::try_from(self.workers.len()).unwrap_or(u32::MAX);
        self.per_floor = counts;
    }

    /// Feeds the state of the module into `hasher`: every person, the count
    /// per floor, then the construction workers.
    pub fn hash_into(&self, hasher: &mut StateHasher) {
        self.pool.hash_into(hasher);
        for count in self.per_floor {
            hasher.u32(count);
        }
        workers::hash_into(self.workers.as_slice(), hasher);
    }

    /// The persons as stored in a save game (S-5).
    pub(crate) fn saved(&self) -> Vec<Person> {
        self.pool.saved()
    }

    /// The construction workers as stored in a save game (format 4).
    pub(crate) fn saved_workers(&self) -> Vec<Worker> {
        self.workers.saved()
    }

    /// `true` if `count` persons of a save game fit under [`MAX_PERSONS`].
    pub(crate) fn fits(count: usize) -> bool {
        Pool::<Person>::fits(count)
    }

    pub(crate) fn validate_stations(&self, build: &Build) -> Result<(), &'static str> {
        station::validate(self.pool.as_slice(), build)
    }

    /// Persons and construction workers of a loaded save game in a world
    /// with `map`, `targets` targets and the delivery points `delivery`.
    ///
    /// # Errors
    ///
    /// `persons` for too many, `person` for the first person off the map,
    /// on an invalid floor, with an unknown target or heading, or with a
    /// step share outside 0 … 1; `workers` for too many construction
    /// workers and `worker` for the first one off the map, with an unknown
    /// state, heading or delivery point, or a load out of range.
    /// `personState` for an unknown group/state or inconsistent travelling
    /// or neutral fields. Station references and queue invariants are checked
    /// separately by [`Self::validate_stations`] before world adoption.
    pub(crate) fn restore(
        saved: Vec<Person>,
        workers: Vec<Worker>,
        map: MapSize,
        targets: usize,
        delivery: Vec<u32>,
    ) -> Result<Self, &'static str> {
        let context = PersonContext {
            map,
            targets: targets.max(1),
        };
        let pool = Pool::restore(saved, &context)?;
        let workers = Pool::restore(workers, &WorkerContext { map, delivery })?;
        let mut persons = Self {
            next: pool.as_slice().to_vec(),
            pool,
            workers,
            per_floor: [0; FLOORS],
            station_telemetry: Vec::new(),
            station_index: StationIndex::default(),
        };
        persons.count_per_floor_serial();
        Ok(persons)
    }
}

/// `true` if a passenger may stand on `pos`: persons other than
/// construction workers never start on terrain (ADR-045).
fn walkable_for_passengers(build: &Build, pos: CellPos) -> bool {
    build
        .grid()
        .cell(pos)
        .is_some_and(|c| AccessProfile::Passenger.rules().walkable(c.flags))
}

fn add_counts(mut a: [u32; FLOORS], b: [u32; FLOORS]) -> [u32; FLOORS] {
    for (x, y) in a.iter_mut().zip(b) {
        *x += y;
    }
    a
}

/// Try a side step only if the next guide rejoins the direct route.
/// Limit attempts to cells where x + y is divisible by four. A cardinal
/// side step changes that sum by one, so it cannot start another detour.
fn approach_heading(p: &Person, fields: &FieldSet, build: &Build) -> u8 {
    let pos = p.pos();
    let direct = fields.dir(p.target, pos);
    if direct >= UP || !(pos.x + pos.y).is_multiple_of(4) {
        return direct;
    }

    let grid = build.grid();
    let Some(here) = grid.cell(pos) else {
        return direct;
    };
    let Some(join) = fields.step_target(p.target, pos, direct) else {
        return direct;
    };
    let Some(next) = grid.cell(join) else {
        return direct;
    };
    if here.marking != crate::build::grid::Marking::None
        || next.marking != crate::build::grid::Marking::None
        || here.zone != next.zone
        || !station::can_step(build, pos, join)
    {
        return direct;
    }

    [0, 2, 4, 6]
        .into_iter()
        .filter(|&heading| heading != direct)
        .find(|&heading| {
            let Some(side) = fields.step_target(p.target, pos, heading) else {
                return false;
            };
            if !grid.cell(side).is_some_and(|cell| {
                cell.zone == here.zone && cell.marking == crate::build::grid::Marking::None
            }) || !station::can_step(build, pos, side)
            {
                return false;
            }
            let rejoin = fields.dir(p.target, side);
            fields.step_target(p.target, side, rejoin) == Some(join)
                && station::can_step(build, side, join)
        })
        .unwrap_or(direct)
}

/// Next state of one person.
fn step_person(mut p: Person, fields: &FieldSet, targets: usize, build: &Build) -> Person {
    // Completion is terminal. In particular an old walking heading must
    // never move a passenger after its first successful completion (3.2/A1).
    if matches!(p.group, GROUP_DEPARTING | GROUP_ARRIVING) && p.state == PASSENGER_COMPLETE {
        return p;
    }
    if p.group != 0 && p.phase != Phase::Approach {
        return p;
    }
    // At a cell centre an adopted field may offer a new route around a
    // build. Never rotate an unfinished edge (its physical position is retained).
    if p.group != 0 && p.progress == 0.0 {
        p.heading = approach_heading(&p, fields, build);
    }
    if p.heading > DOWN {
        // Standing: arrived at the target or without a way to it.
        if p.heading == ARRIVED && targets > 0 && p.group == 0 {
            p.rng ^= p.rng << 13;
            p.rng ^= p.rng >> 17;
            p.rng ^= p.rng << 5;
            p.target = u8::try_from(p.rng as usize % targets).unwrap_or(0);
        }
        p.heading = fields.dir(p.target, p.pos());
        p.progress = 0.0;
        return p;
    }
    if p.group != 0
        && !fields
            .step_target(p.target, p.pos(), p.heading)
            .is_some_and(|next| station::can_step(build, p.pos(), next))
    {
        return p;
    }
    let diagonal = matches!(p.heading, 1 | 3 | 5 | 7);
    p.progress += if diagonal {
        WALK_SPEED * DIAGONAL
    } else {
        WALK_SPEED
    };
    if p.progress >= 1.0 {
        if let Some(next) = fields.step_target(p.target, p.pos(), p.heading) {
            p.x = next.x;
            p.y = next.y;
            p.floor = next.floor;
        }
        p.progress = 0.0;
        p.heading = fields.dir(p.target, p.pos());
    }
    p
}

/// Small deterministic generator for reproducible start states.
pub(crate) struct SplitMix64(pub u64);

impl SplitMix64 {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

// The step rule depends on the numbering of the directions.
const _: () = assert!(DIRS.len() == 8 && UP == 8 && DOWN == 9);

#[cfg(test)]
mod tests {
    use super::*;

    fn person() -> Person {
        Person {
            x: 3,
            y: 4,
            floor: 1,
            heading: 2, // south
            target: 0,
            progress: 0.5,
            rng: 1,
            group: 0,
            state: 0,
            queue_order: 0,
            wait_ticks: 0,
            phase: Phase::None,
            origin: Some(CellPos {
                x: 3,
                y: 4,
                floor: 1,
            }),
        }
    }

    #[test]
    fn flow_snapshot_includes_wait_only_during_waiting_phases() {
        let map = MapSize::new(64, 64).unwrap();
        let mut waiting = person();
        waiting.phase = Phase::Backlog;
        waiting.wait_ticks = 37;
        waiting.origin = None;
        let mut moving = person();
        moving.wait_ticks = 15;
        let persons =
            Persons::restore(vec![waiting, moving], Vec::new(), map, 1, Vec::new()).unwrap();
        let mut flow = Vec::new();
        persons.visit_flow(|p| flow.push(p));
        assert_eq!(flow[0].waiting_ticks, 37);
        assert_eq!(flow[0].origin, None);
        assert_eq!(flow[1].waiting_ticks, 0);
        assert_eq!(
            flow[1].origin,
            Some(CellPos {
                x: 3,
                y: 4,
                floor: 1
            })
        );
    }

    #[test]
    #[ignore = "manual memory measurement"]
    fn report_flow_record_sizes() {
        println!(
            "person={} bytes, flow snapshot={} bytes per person",
            std::mem::size_of::<Person>(),
            std::mem::size_of::<FlowPerson>()
        );
    }

    #[test]
    fn completed_passenger_keeps_even_a_stored_moving_heading_frozen() {
        let build = Build::new(MapSize::new(64, 64).unwrap());
        let fields = FieldSet::empty(&build.grid().snapshot(), 0);
        for group in [GROUP_DEPARTING, GROUP_ARRIVING] {
            let finished = Person {
                group,
                state: PASSENGER_COMPLETE,
                ..person()
            };
            assert_eq!(step_person(finished, &fields, 1, &build), finished);
            let mut persons = Persons::restore(
                vec![finished],
                vec![],
                MapSize::new(64, 64).unwrap(),
                1,
                vec![],
            )
            .unwrap();
            persons.resample_headings(&fields);
            assert_eq!(persons.saved(), vec![finished]);
        }
        let neutral = person();
        assert_ne!(step_person(neutral, &fields, 1, &build), neutral);
    }

    #[test]
    fn view_interpolates_the_current_step() {
        let p = Person {
            group: 1,
            state: 3,
            ..person()
        };
        let v = p.view();
        assert!((v.x - 3.5).abs() < 1e-6 && (v.y - 5.0).abs() < 1e-6);
        assert_eq!((v.group, v.state), (1, 3));
        let standing = Person {
            heading: ARRIVED,
            ..p
        };
        assert!((standing.view().y - 4.5).abs() < 1e-6);
    }

    #[test]
    fn loaded_persons_are_checked_against_map_and_targets() {
        let map = MapSize::new(64, 64).unwrap();
        assert!(Persons::restore(vec![person()], Vec::new(), map, 1, Vec::new()).is_ok());
        assert!(
            Persons::restore(vec![person()], Vec::new(), map, 0, Vec::new()).is_ok(),
            "target 0 without targets"
        );
        for change in [
            |p: &mut Person| p.x = 64,
            |p: &mut Person| p.floor = -3,
            |p: &mut Person| p.heading = 11,
            |p: &mut Person| p.target = 1,
            |p: &mut Person| p.progress = f32::NAN,
            |p: &mut Person| p.progress = 1.5,
            |p: &mut Person| {
                p.origin = Some(CellPos {
                    x: 64,
                    y: 1,
                    floor: 0,
                })
            },
            |p: &mut Person| {
                p.origin = Some(CellPos {
                    x: 1,
                    y: 1,
                    floor: 3,
                })
            },
        ] {
            let mut p = person();
            change(&mut p);
            assert_eq!(
                Persons::restore(vec![p], Vec::new(), map, 1, Vec::new()).err(),
                Some("person")
            );
        }
        assert!(!Persons::fits(MAX_PERSONS + 1));
        // Construction workers belong to a delivery point of the world.
        let worker = Worker::new_at(
            CellPos {
                x: 3,
                y: 4,
                floor: 0,
            },
            7,
        );
        let with = |w: Worker, delivery: Vec<u32>| {
            Persons::restore(Vec::new(), vec![w], map, 1, delivery).err()
        };
        assert_eq!(with(worker, vec![7]), None);
        assert_eq!(with(worker, vec![8]), Some("worker"), "unknown point");
        let off = Worker::new_at(
            CellPos {
                x: 64,
                y: 0,
                floor: 0,
            },
            7,
        );
        assert_eq!(with(off, vec![7]), Some("worker"), "off the map");
        let restored = Persons::restore(Vec::new(), vec![worker; 2], map, 1, vec![7]).unwrap();
        assert_eq!((restored.len(), restored.workers()), (2, 2));
        assert_eq!(restored.per_floor()[2], 2, "workers on the ground floor");
        assert!(!restored.has_active(), "workers do not block the night");
        let restored = Persons::restore(vec![person(); 3], Vec::new(), map, 1, Vec::new()).unwrap();
        assert_eq!(restored.per_floor()[3], 3, "floor 1 counted");
        assert_eq!(restored.saved(), vec![person(); 3]);
    }
}
