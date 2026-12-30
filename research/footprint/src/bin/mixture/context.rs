//! Context at issue time. Only finished pairs may update the local record.
use super::*;

pub(super) const INPUTS: [&str; N] = [
    "log activity relative to cutoff",
    "active years",
    "months per event",
    "two-year activity",
    "local vs regional magnitude mix",
    "depth coverage",
    "deep share",
    "depth spread",
    "log thickness",
    "dominance",
    "stats vs activity",
    "geometry vs stats",
    "previous stats skill",
    "previous geometry skill",
    "past activity error",
    "peak year fraction",
];
#[derive(Clone, Copy, Default)]
struct Track {
    n: f64,
    error: f64,
    statistics: f64,
    geometry: f64,
}
impl Track {
    fn add(&mut self, w: f64, other: Track) {
        self.n += w * other.n;
        self.error += w * other.error;
        self.statistics += w * other.statistics;
        self.geometry += w * other.geometry;
    }
}
// Local point-process gain. Empty cells pay for an overconfident map too.
fn record(p: [f64; 3], n: f64, y: f64) -> Track {
    let [g, a, d] = p;
    let skill = |q: f64, r: f64| y * (q / r).ln() - n * (q - r);
    Track {
        n: n * a,
        error: y - n * a,
        statistics: skill(d, a),
        geometry: skill(g, d),
    }
}

impl Packet {
    pub(super) fn load(issue: i64, n: usize) -> Result<Self> {
        let s: Self = serde_json::from_slice(&fs::read(path(issue))?)?;
        assert_eq!(
            (s.issue, s.through, s.pairs),
            (issue, issue - 1, ((issue - 2002) / 2) as usize)
        );
        assert_eq!(s.counts.len(), n);
        assert_eq!(s.counts.iter().sum::<usize>() == 0, issue == ISSUE);
        assert_eq!(s.activity.len(), n);
        for c in &s.context {
            assert_eq!(c.len(), n);
        }
        for p in &s.maps {
            assert_eq!(p.len(), n);
            assert!(p.iter().all(|&v| v.is_finite() && v > 0.));
            assert!((p.iter().map(|&v| v as f64).sum::<f64>() - 1.).abs() < 1e-6);
        }
        Ok(s)
    }
}

pub(super) struct Window {
    pub issue: i64,
    pub events: usize,
    pub x: Vec<Block>,
    pub p: Vec<[f64; 3]>,
    pub y: Vec<usize>,
}

fn at_issue(grid: &Grid, s: &Packet, past: &[Track], flat: bool) -> Window {
    let [g, a, d] = if flat { [3, 1, 4] } else { [0, 1, 2] };
    let cut = cutoff(&s.maps[a].iter().map(|&v| v as f64).collect::<Vec<_>>());
    let p: Vec<_> = (0..grid.len())
        .map(|i| [g, a, d].map(|j| s.maps[j][i] as f64))
        .collect();
    let x = parallel::map(&(0..p.len()).collect::<Vec<_>>(), |&i| {
        let [lat, lon] = grid.latlon[i];
        let mut track = past[i];
        grid.near(lat, lon, 330., |j, km| {
            track.add((-0.5 * (km / 110.).powi(2)).exp(), past[j]);
        });
        let [years, months, peak, two, region, local] = s.activity[i].map(f64::from);
        let [coverage, deep, spread, thickness, _, _, _, dominance] =
            s.context[usize::from(flat)][i].map(f64::from);
        let [geom, act, dep] = p[i];
        let denom = (track.n + 16.).sqrt();
        [
            (act / cut).ln() / 2.,
            2. * years,
            months,
            0.5 * two,
            local - region,
            coverage,
            deep,
            spread,
            thickness,
            dominance,
            3. * (dep / act).ln(),
            4. * (geom / dep).ln(),
            4. * track.statistics / denom,
            5. * track.geometry / denom,
            0.4 * track.error / denom,
            peak * 2.,
        ]
        .map(|v| {
            assert!(v.is_finite());
            v.clamp(-3., 3.)
        })
    });
    Window {
        issue: s.issue,
        events: s.counts.iter().sum(),
        p,
        x,
        y: s.counts.clone(),
    }
}

pub(super) fn windows(grid: &Grid, packets: &[Packet], flat: bool) -> Vec<Window> {
    let mut past = vec![Track::default(); grid.len()];
    let mut windows = vec![];
    for (k, s) in packets.iter().enumerate() {
        assert_eq!(2004 + 2 * k as i64, s.issue);
        let w = at_issue(grid, s, &past, flat);
        if w.issue < ISSUE {
            for (i, t) in past.iter_mut().enumerate() {
                t.add(1., record(w.p[i], w.events as f64, w.y[i] as f64));
            }
        }
        windows.push(w);
    }
    windows
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_local_loss_even_without_an_event() {
        let t = record([0.04, 0.01, 0.02], 100., 0.);
        assert_eq!(t.statistics, -1.);
        assert_eq!(t.geometry, -2.);
        assert_eq!(t.error, -1.);
    }
    #[test]
    fn identical_maps_have_no_local_gain() {
        let t = record([0.1; 3], 10., 32.);
        assert_eq!([t.geometry, t.statistics], [0.; 2]);
    }
}
