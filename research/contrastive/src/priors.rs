//! Reuse the previous study's exact data streams, grouping and baseline
//! training. Attach a pre-event isolation flag to the aligned annual rows.
use crate::*;

#[derive(Clone, Copy, Debug)]
pub struct Obs {
    pub cell: usize,
    pub month: usize,
    pub cluster: usize,
    pub weight: f64,
}
#[path = "../../reliability/src/priors.rs"]
mod archived;
pub use archived::{active_issued, catalog, issued, targets};

pub struct Annual {
    pub year: i64,
    pub map: Vec<f64>,
    pub active: Vec<f64>,
    pub starts: Vec<Start>,
    pub events: Vec<crate::Obs>,
}
pub fn earlier(
    grid: &Grid,
    rows: &[Event],
    targets: &[Event],
    expected: &Value,
) -> Result<Vec<Annual>> {
    Ok(archived::earlier(grid, rows, targets, expected)?
        .into_iter()
        .map(|a| {
            let year = a.year;
            let observed = &targets[targets.partition_point(|e| e.year < year)
                ..targets.partition_point(|e| e.year <= year)];
            assert_eq!(observed.len(), a.events.len());
            let events = a
                .events
                .into_iter()
                .zip(observed)
                .map(|(o, e)| {
                    assert_eq!(o.cell, grid.index(e.lat, e.lon));
                    crate::Obs {
                        cell: o.cell,
                        month: o.month,
                        quiet: e.independent,
                        cluster: o.cluster,
                        weight: o.weight,
                    }
                })
                .collect();
            Annual {
                year,
                map: a.map,
                active: a.active,
                starts: a.starts,
                events,
            }
        })
        .collect())
}
