//! Bounded aggregate flow queries on the reference terminal.

use std::sync::Arc;
use std::time::Instant;

use openairside_core::datapack::Catalog;
use openairside_core::frame::Snapshot;
use openairside_core::geometry::{CellRect, MapSize};
use openairside_core::query::{Answer, OriginFilter, Query, answer};
use openairside_core::scenario::reference_terminal;

#[test]
#[ignore = "manual release measurement; no hardware-dependent threshold"]
fn measure_flow_snapshot_and_query_with_ten_thousand_people() {
    let map = MapSize::new(2048, 2048).unwrap();
    let world = reference_terminal(map, 768, 45, 10_000, 2026).unwrap();
    let content = Arc::new(Catalog::default());
    let mut snapshot = Snapshot::default();
    let query = Query::Flow {
        area: CellRect {
            floor: 0,
            x0: 0,
            y0: 0,
            x1: 2048,
            y1: 2048,
        },
        bucket: 32,
        origin: OriginFilter::Any,
        target: None,
    };
    let mut captures = Vec::new();
    let mut queries = Vec::new();
    for tick in 0..55 {
        let start = Instant::now();
        snapshot.capture(1, tick, &world, &content);
        let capture = start.elapsed().as_secs_f64() * 1000.0;
        let start = Instant::now();
        let Ok(Answer::Flow(flow)) = answer(&query, &snapshot) else {
            panic!("missing flow")
        };
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(flow.bins.len(), 4096);
        if tick >= 5 {
            captures.push(capture);
            queries.push(elapsed);
        }
    }
    captures.sort_by(f64::total_cmp);
    queries.sort_by(f64::total_cmp);
    println!(
        "10,000 persons, 4,096 bins: capture median {:.3} ms, p99 {:.3} ms; query median {:.3} ms, p99 {:.3} ms",
        captures[25], captures[49], queries[25], queries[49]
    );
}
