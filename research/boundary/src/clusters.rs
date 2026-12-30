//! Bound the influence of a burst on earlier validation coverage. Every
//! occupied cell-month has one vote, as does every connected component in
//! a separate calculation. Neither grouping alters the evaluation targets.
use crate::{
    data::{civil, year},
    geo::{arc, unit},
    grid::Grid,
    sequences::{Case, N},
    Event, ISSUE,
};
use serde::{Deserialize, Serialize};

/// Net gains in hits, before and after assigning one unit per group.
/// A leave-one-out total removes a whole group without rescaling the others.
#[derive(Default, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub raw: i64,
    pub month: f64,
    pub block: f64,
    pub worst_month: f64,
    pub worst_block: f64,
    /// Number of connected groups whose gains and losses do not cancel.
    pub changed: usize,
}

#[derive(Default, Clone)]
pub struct Groups {
    months: Partition,
    blocks: Partition,
}

// Store only observed indices. Pre-group repeated lookups so the hot
// calibration loop needs neither allocation nor a scan over empty cells.
#[derive(Default, Clone)]
struct Partition {
    singles: Vec<usize>,
    members: Vec<usize>,
    ends: Vec<usize>,
}

impl Partition {
    fn new(mut pairs: Vec<(usize, usize)>) -> Self {
        pairs.sort_unstable();
        let mut out = Self::default();
        for rows in pairs.chunk_by(|a, b| a.0 == b.0) {
            if rows.len() == 1 {
                out.singles.push(rows[0].1);
            } else {
                out.members.extend(rows.iter().map(|r| r.1));
                out.ends.push(out.members.len());
            }
        }
        out
    }

    fn count(&self) -> usize {
        self.singles.len() + self.ends.len()
    }

    fn tally(&self, delta: &[i8]) -> (i64, f64, f64, usize) {
        if self.count() == 0 {
            return (0, 0., 0., 0);
        }
        let mut raw = 0;
        let mut peak = -1_i8;
        let mut changed = 0;
        for &i in &self.singles {
            let d = delta[i];
            raw += i64::from(d);
            peak = peak.max(d);
            changed += usize::from(d != 0);
        }
        let mut largest = f64::from(peak);
        let mut total = raw as f64;
        let mut start = 0;
        for &end in &self.ends {
            let net: i64 = self.members[start..end]
                .iter()
                .map(|&i| i64::from(delta[i]))
                .sum();
            let weight = net as f64 / (end - start) as f64;
            total += weight;
            largest = largest.max(weight);
            raw += net;
            changed += usize::from(net != 0);
            start = end;
        }
        (raw, total, total - largest, changed)
    }
}

impl Groups {
    /// Number of occupied cell-months and connected groups, respectively.
    pub fn counts(&self) -> (usize, usize) {
        (self.months.count(), self.blocks.count())
    }

    /// Each candidate's selection changed by -1, 0 or +1. The caller
    /// supplies one value per candidate. Group membership carries the
    /// multiplicity of observations at each static cell.
    pub fn metrics(&self, delta: &[i8]) -> Metrics {
        let (raw, block, worst_block, changed) = self.blocks.tally(delta);
        let (check, month, worst_month, _) = self.months.tally(delta);
        debug_assert_eq!(raw, check);
        Metrics {
            raw,
            block,
            worst_block,
            changed,
            month,
            worst_month,
        }
    }
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

// Each tuple contains the event defining dependence, its geographic cell,
// and the index of the observed candidate in the original choice array.
fn prepare(rows: &[(&Event, usize, usize)], issue: i64, radius: f64) -> Groups {
    assert!(issue <= ISSUE - 2);
    let boundaries: [f64; 24] =
        std::array::from_fn(|i| civil(issue + i as i64 / 12, 1 + i as i64 % 12, 1) as f64);
    let mut months = Vec::with_capacity(rows.len());
    let mut parent: Vec<_> = (0..rows.len()).collect();
    let mut points = Vec::with_capacity(rows.len());
    for (i, &(e, cell, idx)) in rows.iter().enumerate() {
        assert!((boundaries[0]..year(issue + 2)).contains(&e.time));
        let month = boundaries.partition_point(|&t| t <= e.time) - 1;
        months.push((cell * 24 + month, idx));
        let p = unit(e.lat, e.lon);
        points.push(p);
        for j in (0..i).rev() {
            let gap = e.time - rows[j].0.time;
            assert!(gap >= 0.);
            if gap > 30. {
                break;
            }
            if arc(p, points[j]) <= radius + 1e-8 {
                let left = root(&mut parent, j);
                let right = root(&mut parent, i);
                parent[right] = left;
            }
        }
    }
    let blocks = rows
        .iter()
        .enumerate()
        .map(|(i, r)| (root(&mut parent, i), r.2))
        .collect();
    Groups {
        months: Partition::new(months),
        blocks: Partition::new(blocks),
    }
}

/// A transitive chain of M4.8+ events up to 30 days and 100 km apart
/// contributes at most one hit in either direction to the block score.
pub fn static_groups(grid: &Grid, events: &[Event], issue: i64) -> Groups {
    assert!(issue <= ISSUE - 2);
    let rows: Vec<_> = events
        .iter()
        .filter(|e| (issue..issue + 2).contains(&e.year) && e.mag >= 4.8)
        .map(|e| {
            let cell = grid.index(e.lat, e.lon);
            (e, cell, cell)
        })
        .collect();
    prepare(&rows, issue, 100.)
}

/// Group matched starts by their own location and month. Search caps
/// of radius 100 km may overlap when starts are at most 200 km apart.
pub fn active_groups(cases: &[Case], events: &[Event], issue: i64) -> Groups {
    assert!(issue <= ISSUE - 2);
    let rows: Vec<_> = cases
        .iter()
        .enumerate()
        .map(|(i, c)| {
            assert!(c.label < N && events[c.target].time < year(issue + 2));
            (&events[c.source], c.cell, i * N + c.label)
        })
        .collect();
    prepare(&rows, issue, 200.)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(day: f64, lon: f64) -> Event {
        Event {
            time: year(2020) + day,
            year: 2020,
            mag: 5.,
            lat: 0.,
            lon,
            depth: None,
            independent: true,
        }
    }

    #[test]
    fn crossed_cutoff_counts_every_event_but_caps_a_burst() {
        let grid = Grid::new(24);
        let mut rows = vec![event(0., 10.); 46];
        rows.extend([event(1., 90.), event(2., -90.), event(31., 10.)]);
        let g = static_groups(&grid, &rows, 2020);
        assert_eq!(g.counts(), (4, 4));
        let mut d = vec![0; grid.len()];
        d[grid.index(0., 10.)] = -1;
        d[grid.index(0., 90.)] = 1;
        d[grid.index(0., -90.)] = 1;
        let m = g.metrics(&d);
        assert_eq!(m.raw, -45);
        assert_eq!((m.month, m.block), (0., 0.));
        assert_eq!((m.worst_month, m.worst_block), (-1., -1.));
        assert_eq!(m.changed, 4);
    }

    #[test]
    fn overlapping_caps_are_transitive_across_the_dateline_and_months() {
        let events = [
            event(0., 179.),
            event(30., -179.5),
            event(60., -178.),
            event(91., -178.),
        ];
        let cases: Vec<_> = (0..4)
            .map(|i| Case {
                cell: i,
                source: i,
                target: i,
                label: i + 1,
                year: 2020,
                sector: 0,
                features: vec![],
                offsets: vec![],
                origin: [0.; 2],
            })
            .collect();
        let g = active_groups(&cases, &events, 2020);
        assert_eq!(g.counts(), (4, 2));
        let mut delta = vec![0; N * 4];
        delta[1] = 1;
        delta[N + 2] = 1;
        delta[2 * N + 3] = -1;
        delta[3 * N + 4] = 1;
        let m = g.metrics(&delta);
        assert_eq!((m.raw, m.month, m.worst_month), (2, 2., 1.));
        assert!((m.block - 4. / 3.).abs() < 1e-12);
        assert!((m.worst_block - 1. / 3.).abs() < 1e-12);
        assert_eq!(m.changed, 2);
    }

    #[test]
    fn internal_swaps_do_not_count_as_independent_block_gains() {
        let a = event(30., 179.8);
        let b = event(31., -179.8);
        let g = prepare(&[(&a, 3, 0), (&b, 4, 1)], 2020, 100.);
        let m = g.metrics(&[1, -1]);
        assert_eq!(g.counts(), (2, 1));
        assert_eq!(
            (m.block, m.worst_block, m.month, m.worst_month, m.changed),
            (0., 0., 0., -1., 0)
        );
    }

    #[test]
    #[should_panic]
    fn no_calibration_on_an_unfinished_pair() {
        active_groups(&[], &[], ISSUE - 1);
    }
}
