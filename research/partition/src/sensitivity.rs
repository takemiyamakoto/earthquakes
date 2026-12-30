//! Secondary checks on the same forecasts. Only the final evaluation
//! computes these summaries. They never enter the consistency decision.
use super::{Replay, Scored, ISSUE};
use crate::{
    data::pinned,
    geo::{arc, unit},
    inputs::REGIONS,
    Event,
};
use serde_json::{json, Value};

fn root(parent: &mut [usize], mut k: usize) -> usize {
    while parent[k] != k {
        parent[k] = parent[parent[k]];
        k = parent[k];
    }
    k
}

// A pair of 100 km, 30-day search windows may overlap when starts are
// within 200 km and 30 days. Join transitively, even across grid seams.
fn overlaps(starts: &[&Event]) -> Vec<usize> {
    let mut parent: Vec<usize> = (0..starts.len()).collect();
    for (i, a) in starts.iter().enumerate() {
        for j in (0..i).rev() {
            let b = starts[j];
            assert!(a.time >= b.time);
            if a.time - b.time > 30. {
                break;
            }
            if arc(unit(a.lat, a.lon), unit(b.lat, b.lon)) <= 200. + 1e-8 {
                let left = root(&mut parent, j);
                let right = root(&mut parent, i);
                parent[right] = left;
            }
        }
    }
    (0..starts.len()).map(|i| root(&mut parent, i)).collect()
}

fn compare(scores: &[Scored], w: &[f64], selected: usize) -> Value {
    let mass = w.iter().sum::<f64>();
    if mass == 0. {
        return Value::Null;
    }
    let results: Vec<[f64; 2]> = scores[..1003]
        .iter()
        .map(|(records, _)| {
            assert_eq!(records.len(), w.len());
            let mut out = [0.; 2];
            for (r, weight) in records.iter().zip(w) {
                out[0] += weight * f64::from(r.rank <= selected);
                out[1] += weight * r.log;
            }
            out.map(|x| x / mass)
        })
        .collect();
    let median: [f64; 2] = std::array::from_fn(|k| {
        let mut s: Vec<_> = results[4..].iter().map(|r| r[k]).collect();
        s.sort_by(f64::total_cmp);
        s[499]
    });
    let wins: [usize; 2] =
        std::array::from_fn(|k| results[4..].iter().filter(|r| r[k] < results[0][k]).count());
    json!({"observations":w.iter().filter(|&&v|v>0.).count(),"mass":mass,
        "real":results[0],"history":results[1],"fixed":results[2],"summary":results[3],
        "shuffleMedian":median,"shuffleWins":wins})
}

impl Replay<'_> {
    pub(super) fn checks(&self, history: &[Event], maps: &[Scored], caps: &[Scored]) -> Value {
        let mut counts = vec![[0usize; 2]; REGIONS];
        for e in history.iter().filter(|e| e.year >= 1973 && e.mag >= 4.) {
            assert!(e.year < ISSUE);
            if let Some(z) = e.depth.filter(|z| (0. ..=700.).contains(z)) {
                let r = self.regions[self.grid.index(e.lat, e.lon)];
                counts[r][usize::from(pinned(z))] += 1;
            }
        }
        let starts: Vec<_> = self.cases.iter().map(|c| &self.events[c.source]).collect();
        let blocks = overlaps(&starts);
        let mut sizes = vec![0; blocks.len()];
        for &k in &blocks {
            sizes[k] += 1;
        }
        let balanced: Vec<_> = blocks.iter().map(|&k| 1. / sizes[k] as f64).collect();
        let isolated: Vec<_> = blocks.iter().map(|&k| f64::from(sizes[k] == 1)).collect();
        let dest: Vec<_> =
            (self.events.partition_point(|r| r.year < ISSUE)..self.events.len()).collect();
        let source: Vec<_> = self.cases.iter().map(|c| c.source).collect();
        let group = |i: usize| self.regions[self.marks[i].cell];
        let idx = |i: usize| {
            group(i)
                + REGIONS * (self.marks[i].month - 1 + 12 * (self.events[i].year - ISSUE) as usize)
        };
        let mut frequency = vec![0; 24 * REGIONS];
        for &i in &dest {
            frequency[idx(i)] += 1;
        }
        let weights: Vec<_> = dest
            .iter()
            .map(|&i| 1. / frequency[idx(i)] as f64)
            .collect();
        let split = |indices: &[usize], scores: &[Scored], cutoff| {
            let slice = |high: bool| {
                let w: Vec<_> = indices
                    .iter()
                    .map(|&i| {
                        let [free, pin] = counts[group(i)];
                        f64::from(free + pin >= 8 && (pin >= free) == high)
                    })
                    .collect();
                compare(scores, &w, cutoff)
            };
            json!({"high":slice(true),"low":slice(false)})
        };
        let n = self.grid.len().div_ceil(20);
        json!({"columns":["hitRate","meanLog"],
            "equalRegionMonths":compare(maps,&weights,n),
            "equalSequenceBlocks":compare(caps,&balanced,5),
            "isolatedSequences":compare(caps,&isolated,5),
            "staticPinned":split(&dest,maps,n),"activePinned":split(&source,caps,5)})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_join_overlapping_caps_across_dateline_and_years() {
        let at = |lon, time| Event {
            year: 2024,
            lat: 0.,
            lon,
            time,
            depth: None,
            mag: 5.,
            independent: true,
        };
        let rows = [
            at(179., 0.),
            at(-179.6, 22.),
            at(-178.1, 43.),
            at(-178.1, 74.),
        ];
        let g = overlaps(&rows.iter().collect::<Vec<_>>());
        assert_eq!(g[0], g[1]);
        assert_eq!(g[1], g[2]);
        assert_ne!(g[2], g[3]);
    }
}
