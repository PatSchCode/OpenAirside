//! Step 3.3: the live grid and the rebuilt guide agree about a blocked approach.

use openairside_core::build::grid::{Marking, Zone};
use openairside_core::build::target::TerminalStationKind;
use openairside_core::frame::Snapshot;
use openairside_core::geometry::{CellPos, CellRect, MapSize};
use openairside_core::query::{Answer, Query, answer};
use openairside_core::wayfinding::flowfield::{ARRIVED, UNREACHABLE};
use openairside_core::world::World;

fn check_in_status(world: &World, tick: u32) -> (bool, Option<String>) {
    let mut snapshot = Snapshot::default();
    snapshot.capture(1, tick, world, &std::sync::Arc::default());
    let Ok(Answer::TerminalStations(stations)) = answer(&Query::TerminalStations {}, &snapshot)
    else {
        panic!("terminal station telemetry missing");
    };
    let station = stations
        .iter()
        .find(|station| station.kind == TerminalStationKind::CheckIn)
        .unwrap();
    let payload = serde_json::to_value(station).unwrap();
    (
        station.blocked,
        payload
            .get("pathBlockReason")
            .map(|reason| reason.as_str().expect("reason code").to_owned()),
    )
}

#[test]
fn a_wall_through_the_only_passage_has_a_distinct_diagnosis() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    let mut world = World::small_terminal(MapSize::new(64, 64).unwrap(), 1, 17).unwrap();
    world.rebuild_fields_now(&pool);
    let start = world.persons().position(0).unwrap();
    let check_in = world
        .build()
        .stations()
        .iter()
        .find(|station| station.kind == TerminalStationKind::CheckIn)
        .unwrap()
        .target;
    let entry = world.build().targets()[usize::from(check_in)].cells[0];
    let wall = CellRect {
        floor: start.floor,
        x0: start.x + 1,
        y0: 24,
        x1: start.x + 2,
        y1: 40,
    };
    assert!(start.x + 1 < entry.x);
    assert_eq!(check_in_status(&world, 0), (false, None));

    // Changing only the entry's zone leaves the floor connected.
    let original = world.build().grid().cell(entry).unwrap();
    let mut restricted = original;
    restricted.zone = Zone::Airside as u8;
    world.build_mut().grid_mut().set(entry, restricted).unwrap();
    world.rebuild_fields_now(&pool);
    assert_eq!(
        world.wayfinding().fields().dir(check_in, start),
        UNREACHABLE
    );
    world.step(&pool, &pool, 0, true);
    assert_eq!(
        check_in_status(&world, 1),
        (true, Some("zoneRule".into())),
        "zone rule only"
    );
    let security = CellPos {
        x: entry.x - 1,
        ..entry
    };
    let security_original = world.build().grid().cell(security).unwrap();
    let mut security_cell = security_original;
    security_cell.zone = Zone::Security as u8;
    world
        .build_mut()
        .grid_mut()
        .set(security, security_cell)
        .unwrap();
    assert_eq!(check_in_status(&world, 1).1, None, "old zone field");
    world.rebuild_fields_now(&pool);
    assert!(world.wayfinding().fields().dir(check_in, start) < ARRIVED);
    assert_eq!(
        check_in_status(&world, 1),
        (false, None),
        "legal security route"
    );
    world
        .build_mut()
        .grid_mut()
        .set(security, security_original)
        .unwrap();
    world.build_mut().grid_mut().set(entry, original).unwrap();
    world.rebuild_fields_now(&pool);
    world.step(&pool, &pool, 1, true);

    world.set_walls(wall, true).unwrap();
    assert_eq!(check_in_status(&world, 2).1, None, "old open field");
    world.rebuild_fields_now(&pool);
    assert_eq!(
        world.wayfinding().fields().dir(check_in, start),
        UNREACHABLE
    );
    assert_eq!(
        check_in_status(&world, 2),
        (true, Some("disconnected".into()))
    );
    world.build_mut().grid_mut().set(entry, restricted).unwrap();
    world.rebuild_fields_now(&pool);
    assert_eq!(
        check_in_status(&world, 2),
        (true, Some("disconnected".into())),
        "wall and zone together"
    );
    world.build_mut().grid_mut().set(entry, original).unwrap();
    world.rebuild_fields_now(&pool);

    // Opening just one cell gives a legal detour around the remaining wall.
    world
        .set_walls(
            CellRect {
                y1: wall.y0 + 1,
                ..wall
            },
            false,
        )
        .unwrap();
    assert_eq!(check_in_status(&world, 2).1, None, "old blocked field");
    world.rebuild_fields_now(&pool);
    assert!(world.wayfinding().fields().dir(check_in, start) < ARRIVED);
    assert_eq!(check_in_status(&world, 2).1, None, "legal detour");
    for tick in 2..200 {
        world.step(&pool, &pool, tick, true);
        if world.persons().position(0) == Some(entry) {
            assert_eq!(check_in_status(&world, tick), (false, None));
            return;
        }
    }
    panic!("same passenger did not reach the original check-in via the detour");
}

#[test]
fn a_staff_zone_blocks_check_in_until_the_passage_is_reopened() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    let mut world = World::small_terminal(MapSize::new(64, 64).unwrap(), 1, 17).unwrap();
    world.rebuild_fields_now(&pool);
    let start = world.persons().position(0).unwrap();
    let check_in = world
        .build()
        .stations()
        .iter()
        .find(|station| station.kind == TerminalStationKind::CheckIn)
        .unwrap()
        .target;
    let entry = world.build().targets()[usize::from(check_in)].cells[0];
    let old_direction = world.wayfinding().fields().dir(check_in, start);
    let old_cost = world
        .wayfinding()
        .fields()
        .path_cost(check_in, start)
        .unwrap();
    assert!(old_direction < ARRIVED && start.x + 1 < entry.x);

    // The terminal spans rows 24 through 39 on this map. All ways from the
    // start to check-in cross this column, including diagonal approaches.
    let strip: Vec<_> = (24..40)
        .map(|y| {
            let at = CellPos {
                x: start.x + 1,
                y,
                ..start
            };
            (at, world.build().grid().cell(at).unwrap())
        })
        .collect();
    for &(at, cell) in &strip {
        world
            .build_mut()
            .grid_mut()
            .set(at, cell.with_staff_zone(true))
            .unwrap();
    }

    // Direct grid edits leave the old field installed until we rebuild it.
    for tick in 0..20 {
        world.step(&pool, &pool, tick, true);
        assert_eq!(world.persons().position(0), Some(start));
    }
    assert_eq!(
        world.wayfinding().fields().dir(check_in, start),
        old_direction
    );
    assert_eq!(check_in_status(&world, 20), (true, None), "old field");

    world.rebuild_fields_now(&pool);
    assert_eq!(
        world.wayfinding().fields().dir(check_in, start),
        UNREACHABLE
    );
    for tick in 20..40 {
        world.step(&pool, &pool, tick, true);
        assert_eq!(world.persons().position(0), Some(start));
    }
    assert_eq!(
        check_in_status(&world, 40),
        (true, Some("staffZone".into()))
    );
    let original_start = world.build().grid().cell(start).unwrap();
    let mut marked_start = original_start;
    marked_start.marking = Marking::Preferred;
    world
        .build_mut()
        .grid_mut()
        .set(start, marked_start)
        .unwrap();
    assert_eq!(check_in_status(&world, 40).1.as_deref(), Some("staffZone"));
    world
        .build_mut()
        .grid_mut()
        .set(start, original_start)
        .unwrap();

    world
        .set_walls(
            CellRect {
                floor: start.floor,
                x0: start.x + 1,
                y0: 24,
                x1: start.x + 2,
                y1: 40,
            },
            true,
        )
        .unwrap();
    let entry_cell = world.build().grid().cell(entry).unwrap();
    world
        .build_mut()
        .grid_mut()
        .set(entry, entry_cell.with_staff_zone(true))
        .unwrap();
    world.rebuild_fields_now(&pool);
    assert_eq!(
        check_in_status(&world, 40),
        (true, Some("disconnected".into()))
    );

    world.build_mut().grid_mut().set(entry, entry_cell).unwrap();
    for &(at, cell) in &strip {
        world
            .build_mut()
            .grid_mut()
            .set(at, cell.with_staff_zone(true))
            .unwrap();
    }
    world.rebuild_fields_now(&pool);
    assert_eq!(check_in_status(&world, 40).1.as_deref(), Some("staffZone"));

    let (opening, cell) = strip[0];
    world.build_mut().grid_mut().set(opening, cell).unwrap();
    assert_eq!(check_in_status(&world, 40).1, None, "old field");
    world.rebuild_fields_now(&pool);
    assert!(world.wayfinding().fields().dir(check_in, start) < ARRIVED);
    assert_eq!(check_in_status(&world, 40).1, None, "legal detour");

    for (at, cell) in strip {
        world.build_mut().grid_mut().set(at, cell).unwrap();
    }
    world.rebuild_fields_now(&pool);
    assert_eq!(
        world.wayfinding().fields().dir(check_in, start),
        old_direction
    );
    assert_eq!(
        world.wayfinding().fields().path_cost(check_in, start),
        Some(old_cost)
    );

    for tick in 40..140 {
        world.step(&pool, &pool, tick, true);
        if world.persons().position(0) == Some(entry) {
            assert_eq!(check_in_status(&world, tick), (false, None));
            println!(
                "staff-zone recovery: direction {old_direction}, cost {old_cost}, {} walking ticks",
                tick - 39
            );
            return;
        }
    }
    panic!("same passenger did not reach the original check-in after reopening");
}
