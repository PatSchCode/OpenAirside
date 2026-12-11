//! Step 3.3, FR-018: floor markings reduce time spent walking to check-in.

use openairside_core::build::grid::Marking;
use openairside_core::build::target::TerminalStationKind;
use openairside_core::geometry::{CellPos, MapSize};
use openairside_core::time::{TICKS_PER_GAME_HOUR, Tick};
use openairside_core::world::World;

fn check_in_approach(pool: &rayon::ThreadPool, marked: bool) -> (Vec<CellPos>, Tick) {
    let map = MapSize::new(64, 64).unwrap();
    let mut world = World::small_terminal(map, 1, 17).unwrap();
    let start = world.persons().position(0).unwrap();
    let check_in = world
        .build()
        .stations()
        .iter()
        .find(|station| station.kind == TerminalStationKind::CheckIn)
        .unwrap();
    let entrance = world.build().targets()[usize::from(check_in.target)].cells[0];
    assert_ne!(start, entrance);

    if marked {
        let grid = world.build_mut().grid_mut();
        for y in start.y.min(entrance.y)..=start.y.max(entrance.y) {
            for x in start.x.min(entrance.x)..=start.x.max(entrance.x) {
                let pos = CellPos { x, y, floor: 0 };
                let mut cell = grid.cell(pos).unwrap();
                assert!(cell.walkable());
                cell.marking = Marking::Preferred;
                grid.set(pos, cell).unwrap();
            }
        }
    }

    world.rebuild_fields_now(pool);
    let mut visited = vec![start];
    for tick in 0..TICKS_PER_GAME_HOUR {
        world.step(pool, pool, tick, true);
        let pos = world.persons().position(0).unwrap();
        if visited.last() != Some(&pos) {
            visited.push(pos);
        }
        if pos == entrance {
            return (visited, tick + 1);
        }
    }
    panic!("Passenger did not reach check-in (marked={marked})");
}

#[test]
fn floor_markings_shorten_walking_time_to_check_in() {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .unwrap();
    let (unmarked_path, unmarked_ticks) = check_in_approach(&pool, false);
    let (marked_path, marked_ticks) = check_in_approach(&pool, true);

    assert_eq!(
        (marked_path.first(), marked_path.last()),
        (unmarked_path.first(), unmarked_path.last())
    );
    assert!(
        marked_ticks < unmarked_ticks,
        "markings should shorten the approach: marked {marked_ticks} ticks, unmarked {unmarked_ticks} ticks"
    );
    assert!(
        unmarked_path.len() > marked_path.len(),
        "the time difference must come from walking additional cells"
    );
    println!("check-in approach: marked {marked_ticks} ticks, unmarked {unmarked_ticks} ticks");
}
