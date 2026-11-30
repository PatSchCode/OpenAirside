//! Step 3.3: the live grid and the rebuilt guide agree about a blocked approach.

use openairside_core::build::target::TerminalStationKind;
use openairside_core::geometry::{CellPos, MapSize};
use openairside_core::wayfinding::flowfield::{ARRIVED, UNREACHABLE};
use openairside_core::world::World;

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

    world.rebuild_fields_now(&pool);
    assert_eq!(
        world.wayfinding().fields().dir(check_in, start),
        UNREACHABLE
    );
    for tick in 20..40 {
        world.step(&pool, &pool, tick, true);
        assert_eq!(world.persons().position(0), Some(start));
    }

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
            println!(
                "staff-zone recovery: direction {old_direction}, cost {old_cost}, {} walking ticks",
                tick - 39
            );
            return;
        }
    }
    panic!("same passenger did not reach the original check-in after reopening");
}
