//! Auxiliary M4.0–4.79 training labels. Coverage is determined separately at
//! each historical issue. Neither the mask nor the labels use reported depth.
use crate::{
    geo::offset,
    grid::Grid,
    inputs::{region, REGIONS},
    sequences::{self, Case},
    Event, ISSUE,
};
use curved_patches::rng::Rng;
use serde_json::{json, Value};

const MAX_CASES: usize = 200;

pub struct Aux {
    pub y: Vec<f64>,
    pub mass: Vec<f64>,
    pub covered: Vec<bool>,
    pub cases: Vec<Case>,
    pub trace: Value,
}

fn small(e: &Event) -> bool {
    (4.0..4.8).contains(&e.mag)
}

// Check for a low-magnitude reporting deficit, a proxy rather than proof of
// completeness. In both preceding three-year periods require enough records
// and no reversal of the two half-band counts. The six-year histogram must
// also decrease from the first bin to the next and have at least 1.5 times
// as many M4.0–4.39 reports as M4.4–4.79 (a b=1 law would imply about 2.5).
fn supported(halves: &[[usize; 3]; 2]) -> bool {
    let (mut low, mut mid, mut high) = (0, 0, 0);
    for &[a, b, c] in halves {
        if a + b + c < 20 || a + b < c {
            return false;
        }
        low += a;
        mid += b;
        high += c;
    }
    low >= mid && 2 * (low + mid) >= 3 * high
}

fn coverage(grid: &Grid, before: &[Event], issue: i64) -> (Vec<bool>, usize) {
    let mut counts = vec![[[0; 3]; 2]; REGIONS];
    for e in before.iter().filter(|e| e.year >= issue - 6 && small(e)) {
        assert!(e.year < issue);
        let half = usize::from(e.year >= issue - 3);
        let band = usize::from(e.mag >= 4.2) + usize::from(e.mag >= 4.4);
        counts[region(grid, grid.index(e.lat, e.lon))][half][band] += 1;
    }
    let areas: Vec<_> = counts.iter().map(supported).collect();
    let cells = (0..grid.len()).map(|i| areas[region(grid, i)]).collect();
    (cells, areas.iter().filter(|&&v| v).count())
}

pub fn prepare(grid: &Grid, rows: &[Event], issue: i64) -> Aux {
    assert!(issue + 2 <= ISSUE);
    let begin = rows.partition_point(|e| e.year < issue);
    let end = rows.partition_point(|e| e.year < issue + 2);
    let before = &rows[..begin];
    let (covered, regions) = coverage(grid, before, issue);
    let mut y = vec![0_f64; grid.len()];
    for e in rows[begin..end].iter().filter(|e| small(e)) {
        let i = grid.index(e.lat, e.lon);
        if covered[i] {
            y[i] += 1.;
        }
    }
    // Preserve raw counts separately. Reduce the influence of repeated
    // events at the same location on this auxiliary fit.
    let mass = y.iter().map(|v| v.sqrt()).collect();

    // Match on the entire M4+ catalog first. In particular, a large nearby
    // report can break isolation or use up a match. Requiring coverage at
    // every tile center avoids selecting a case by the successor's direction.
    let tiles = sequences::offsets();
    let (mut pairs, _) = sequences::pairs_above(&rows[..end], issue, 4.);
    pairs.retain(|&(a, b)| {
        let e = &rows[a];
        small(e)
            && small(&rows[b])
            && covered[grid.index(e.lat, e.lon)]
            && tiles.iter().all(|&[east, north]| {
                let [lat, lon] = offset(e.lat, e.lon, east as f64, north as f64);
                covered[grid.index(lat, lon)]
            })
    });
    let matches = pairs.len();
    if matches > MAX_CASES {
        // An issue-specific draw without replacement, shared by all assignments.
        let mut rng = Rng::new(903000 + issue as u64);
        for i in 0..MAX_CASES {
            let j = i + rng.below(matches - i);
            pairs.swap(i, j);
        }
        pairs.truncate(MAX_CASES);
        pairs.sort_unstable();
    }
    let cases = sequences::from_pairs(grid, before, &rows[..end], issue, pairs);
    let trace = json!({
        "coverageFrom": issue - 6,
        "coverageThrough": issue - 1,
        "regions": regions,
        "cells": covered.iter().filter(|&&v| v).count(),
        "staticEvents": y.iter().sum::<f64>() as usize,
        "activeMatches": matches,
        "activeSampled": cases.len(),
    });
    Aux {
        y,
        mass,
        covered,
        cases,
        trace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::year;

    #[test]
    fn screen_needs_persistence_and_no_lower_band_deficit() {
        assert!(supported(&[[6, 6, 8]; 2]));
        assert!(!supported(&[[6, 6, 7], [7, 6, 8]]));
        assert!(!supported(&[[3, 6, 11], [30, 7, 7]]));
        assert!(!supported(&[[3, 9, 8]; 2]));
        assert!(!supported(&[[6, 5, 9]; 2]));
    }

    fn event(y: i64, day: usize, mag: f64) -> Event {
        Event {
            year: y,
            time: year(y) + day as f64,
            lat: 2.5,
            lon: 2.5,
            mag,
            depth: None,
            independent: false,
        }
    }

    #[test]
    fn small_cases_keep_original_indices_and_respect_prior_large_reports() {
        let grid = Grid::new(240);
        let mut rows = vec![];
        for y in [1998, 2001] {
            for d in 0..20 {
                rows.push(event(y, d, if d < 12 { 4. } else { 4.79 }));
            }
        }
        rows.extend([
            event(2003, 360, 4.8),
            event(2004, 1, 4.1),
            event(2004, 2, 4.2),
            event(2004, 40, 4.3),
            event(2004, 41, 4.4),
            event(2004, 80, 4.5),
            event(2004, 81, 5.2),
            event(2004, 82, 4.6),
            event(2006, 1, 4.1),
        ]);
        let aux = prepare(&grid, &rows, 2004);
        let cell = grid.index(2.5, 2.5);
        assert!(aux.covered[cell]);
        assert_eq!(aux.trace["regions"], 1);
        assert_eq!(aux.y[cell], 6.);
        assert_eq!(aux.mass[cell], 6_f64.sqrt());
        assert_eq!(aux.cases.len(), 1);
        let case = &aux.cases[0];
        assert_eq!((case.source, case.target), (43, 44));
        assert_eq!(case.features.len(), 100);
        // The source magnitude in the sequence features is its observed 4.3.
        assert!((case.features[0][1] - case.features[0][0] * (4.3 - 5.5)).abs() < 1e-5);
        let no_history = prepare(&grid, &rows[40..], 2004);
        assert_eq!(no_history.trace["regions"], 0);
        assert!(no_history.cases.is_empty());
        assert_eq!(no_history.y[cell], 0.);
    }

    #[test]
    #[should_panic]
    fn auxiliary_task_cannot_include_replay_years() {
        prepare(&Grid::new(10), &[], ISSUE - 1);
    }
}
