//! Split historical counts at each issue. No outcome depths enter a target.
//! Dates within the two-year window supply labels only, never covariates.
use super::*;

#[derive(Deserialize)]
struct Event {
    time: String,
    latitude: f64,
    longitude: f64,
    mag: f64,
}
#[derive(Clone, Copy)]
pub(super) struct Mark {
    month: i64,
    cell: usize,
    mag: f64,
}
pub(super) fn archive(g: &Grid, file: &str) -> Result<Vec<Mark>> {
    let mut marks = vec![];
    for r in
        csv::Reader::from_path(root().join(".cache/footprint").join(file))?.deserialize::<Event>()
    {
        let r = r?;
        let year = r.time[..4].parse::<i64>()?;
        let m = r.time[5..7].parse::<i64>()?;
        if year >= ISSUE || !(1..=12).contains(&m) || r.mag < 4. {
            return Err("invalid earlier catalog".into());
        }
        if year >= 1973 {
            marks.push(Mark {
                month: 12 * year + m - 1,
                cell: g.index(r.latitude, r.longitude),
                mag: r.mag,
            });
        }
    }
    assert!(marks.windows(2).all(|w| w[0].month <= w[1].month));
    Ok(marks)
}
#[derive(Default, Clone, Copy)]
struct Count {
    all: f64,
    occupied: f64,
    large: f64,
    active: f64,
    major: f64,
    recent: f64,
    recent_large: f64,
    magnitude: f64,
}
impl Count {
    fn add(&mut self, t: Self, w: f64) {
        self.all += t.all * w;
        self.occupied += t.occupied * w;
        self.large += t.large * w;
        self.active += t.active * w;
        self.major += t.major * w;
        self.recent += t.recent * w;
        self.recent_large += t.recent_large * w;
        self.magnitude += t.magnitude * w;
    }
    fn burst(&self) -> f64 {
        ((self.large + 4.) / (self.active + 3.)).ln()
    }
    fn share(&self) -> f64 {
        (4. * (self.active + 1.) / (self.occupied + 4.)).ln()
    }
}
fn count(past: &[Mark], issue: i64, n: usize) -> Vec<Count> {
    let mut seen = vec![[0; 2]; n];
    let mut c = vec![Count::default(); n];
    for &Mark { cell, month, mag } in past {
        assert!(month < issue * 12);
        let t = &mut c[cell];
        let last = &mut seen[cell];
        t.all += 1.;
        if last[0] != month {
            t.occupied += 1.;
            last[0] = month;
        }
        let recent = month >= 12 * (issue - 10);
        if recent {
            t.recent += 1.;
        }
        if mag >= 4.8 {
            t.large += 1.;
            t.magnitude += (mag - 4.8).min(2.);
            if last[1] != month {
                t.active += 1.;
                last[1] = month;
            }
            if mag >= 6. {
                t.major += 1.;
            }
            if recent {
                t.recent_large += 1.;
            }
        }
    }
    c
}
fn targets(events: &[Mark], issue: i64, n: usize) -> (Vec<usize>, Vec<usize>) {
    let mut last = vec![0; n];
    let mut total = vec![0; n];
    let mut active = vec![0; n];
    for &Mark { month, cell, mag } in events {
        assert!((issue * 12..(issue + 2) * 12).contains(&month));
        if mag >= 4.8 {
            total[cell] += 1;
            if last[cell] != month {
                active[cell] += 1;
                last[cell] = month;
            }
        }
    }
    (total, active)
}

#[derive(Deserialize)]
struct Density {
    issue: i64,
    through: i64,
    pairs: usize,
    maps: [Vec<f32>; 5],
    activity: Vec<[f32; 6]>,
    context: [Vec<[f32; 8]>; 2],
    counts: Vec<usize>,
}
#[derive(Deserialize)]
struct Direct {
    issue: i64,
    fitted_through: i64,
    fixed: bool,
    context: Vec<[f32; 10]>,
    history: Vec<f32>,
    geometry: Vec<f32>,
    initial: Vec<f32>,
}
pub(super) struct Window {
    pub issue: i64,
    pub y: Vec<usize>,
    pub months: Vec<usize>,
    pub stats: Vec<f64>,
    pub network: Vec<f64>,
    pub base: Vec<f64>,
    pub x: [Vec<Row>; BLOCKS],
}
fn verify(p: &[f32], n: usize) {
    assert_eq!(p.len(), n);
    assert!(p.iter().all(|&a| a.is_finite() && a > 0.));
    assert!((p.iter().map(|&a| a as f64).sum::<f64>() - 1.).abs() < 1e-6);
}

pub(super) const LABELS: [[&str; D]; BLOCKS] = [
    [
        "network / stats",
        "stats / activity",
        "network activity / activity",
        "log rate",
        "log rate squared",
        "active years",
        "months per event",
        "peak year",
        "two-year activity",
        "regional large share",
        "local large share",
        "depth coverage",
        "deep share",
        "depth spread",
        "deep × rate",
        "deep × persistence",
    ],
    [
        "M4.8 occupied months / rate",
        "M4 occupied months / rate",
        "M4.8 multiplicity",
        "M4.8 share of months",
        "regional multiplicity",
        "regional occupied share",
        "regional large share",
        "regional major share",
        "regional excess magnitude",
        "local excess magnitude",
        "ten-year M4.8 activity",
        "ten-year M4 activity",
        "regional recent large share",
        "regional M4 concentration",
        "regional M4.8 concentration",
        "local vs regional recurrence",
    ],
    [
        "Direct / history",
        "Direct / initial",
        "3D correction / stats",
        "log length",
        "log width",
        "log thickness",
        "deep component share",
        "dip",
        "bend",
        "component persistence",
        "component concentration",
        "recent fraction",
        "dominance",
        "projection × recurrence",
        "dip × deep",
        "thickness × depth spread",
    ],
];

fn bounded(r: Row) -> Row {
    r.map(|x| {
        assert!(x.is_finite());
        x.clamp(-3., 3.)
    })
}
pub(super) fn load(
    g: &Grid,
    events: &[Mark],
    catalog: &[Mark],
    issue: i64,
    arm: Arm,
) -> Result<Window> {
    let n = g.len();
    let folder = root().join(".cache/footprint");
    let s: Density =
        serde_json::from_slice(&fs::read(folder.join(format!("mixture-v1/{issue}.json")))?)?;
    assert_eq!(
        (s.issue, s.through, s.pairs),
        (issue, issue - 1, ((issue - 2002) / 2) as usize)
    );
    let flat = arm == Arm::Fixed;
    let label = if flat { "flat" } else { "3d" };
    let direct: Direct = serde_json::from_slice(&fs::read(
        folder.join(format!("trust/{issue}-{label}.json")),
    )?)?;
    assert_eq!(
        (direct.issue, direct.fitted_through, direct.fixed),
        (issue, issue - 1, flat)
    );
    let bytes = fs::read(folder.join(format!("frontier-v1/{issue}.bin")))?;
    assert_eq!(bytes.len(), 12 * n);
    let maps = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
        .collect::<Vec<_>>();
    for p in maps.chunks(n) {
        verify(p, n);
    }
    for p in &s.maps {
        verify(p, n);
    }
    let k = match arm {
        Arm::Measured => 0,
        Arm::Fixed => 2,
        Arm::Summary => 1,
    };
    let network = maps[k * n..(k + 1) * n]
        .iter()
        .copied()
        .map(f64::from)
        .collect::<Vec<_>>();
    let stats = s.maps[if flat { 4 } else { 2 }]
        .iter()
        .copied()
        .map(f64::from)
        .collect::<Vec<_>>();
    let base = normalize(
        network
            .iter()
            .zip(&stats)
            .map(|(a, b)| (a * b).sqrt())
            .collect(),
    );
    let past = events.partition_point(|e| e.month < issue * 12);
    let start = catalog.partition_point(|e| e.month < issue * 12);
    let end = catalog.partition_point(|e| e.month < (issue + 2) * 12);
    let (y, months) = targets(&catalog[start..end], issue, n);
    assert_eq!(y, s.counts);
    assert_eq!(y.iter().sum::<usize>() == 0, issue == ISSUE);
    let counts = count(&events[..past], issue, n);
    let mut x: [Vec<Row>; BLOCKS] = std::array::from_fn(|_| Vec::with_capacity(n));
    let occupied = counts.iter().map(|c| c.occupied).sum::<f64>();
    let active = counts.iter().map(|c| c.active).sum::<f64>();
    for i in 0..n {
        let a = s.maps[1][i] as f64;
        let [years, months_per, peak, two, region, local] = s.activity[i].map(f64::from);
        let [coverage, deep, spread, ..] = s.context[usize::from(flat)][i].map(f64::from);
        let rate = (base[i] * n as f64).ln_1p() - 2.5;
        x[0].push(bounded([
            3. * (network[i] / stats[i]).ln(),
            4. * (stats[i] / a).ln(),
            3. * (maps[n + i] as f64 / a).ln(),
            rate,
            rate * rate / 2.,
            years * 2.,
            months_per,
            peak * 2.,
            two,
            region,
            local,
            coverage * 2.,
            deep * 2.,
            spread,
            deep * rate,
            deep * months_per,
        ]));
        let c = counts[i];
        let [lat, lon] = g.latlon[i];
        let mut r = Count::default();
        g.near(lat, lon, 420., |j, d| {
            r.add(counts[j], (-0.5 * (d / 140.).powi(2)).exp())
        });
        let rate_ratio = |y: f64, t: f64| ((y + 1.) / (base[i] * t + 1.)).ln();
        let recent = |v: f64, t: f64| ((v + 1.) / (1. + 10. * t / (issue - 1973) as f64)).ln();
        let mag = |t: Count| 4. * (t.magnitude - 0.4 * t.large) / (t.large + 10.);
        x[1].push(bounded([
            rate_ratio(c.active, active),
            rate_ratio(c.occupied, occupied),
            c.burst(),
            c.share(),
            r.burst(),
            r.share(),
            (4. * (r.large + 5.) / (r.all + 20.)).ln(),
            (20. * (r.major + 2.) / (r.large + 40.)).ln(),
            mag(r),
            mag(c),
            recent(c.recent_large, c.large),
            recent(c.recent, c.all),
            (4. * (r.recent_large + 4.) / (r.recent + 16.)).ln(),
            ((r.all + 6.) / (r.occupied + 5.)).ln(),
            (r.large + 1.).ln() / 3.,
            c.share() - r.share(),
        ]));
        let shape = if arm == Arm::Summary {
            [0.; D]
        } else {
            let [length, width, thick, under, dip, bend, activity, cluster, recent, dominance] =
                direct.context[i].map(f64::from);
            let log = (direct.geometry[i] as f64 / direct.history[i] as f64).ln();
            let shift = (direct.geometry[i] as f64 / direct.initial[i] as f64).ln();
            let adjustment = (s.maps[if flat { 3 } else { 0 }][i] as f64 / stats[i]).ln();
            [
                log,
                shift,
                4. * adjustment,
                length,
                width,
                thick,
                under,
                dip,
                bend,
                activity,
                cluster,
                recent,
                dominance,
                log * months_per,
                dip * deep,
                thick * spread,
            ]
        };
        x[2].push(bounded(shape));
    }
    Ok(Window {
        issue,
        y,
        months,
        stats,
        network,
        base,
        x,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_small_event_cannot_hide_a_first_large_event() {
        let e = |month, mag| Mark {
            cell: 0,
            month,
            mag,
        };
        let events = [e(24000, 4.1), e(24000, 5.), e(24000, 5.2), e(24001, 5.)];
        let (n, m) = targets(&events, 2000, 2);
        assert_eq!(n, [3, 0]);
        assert_eq!(m, [2, 0]);
        let c = count(&events, 2002, 2);
        assert_eq!(
            (c[0].occupied, c[0].active, c[0].all, c[0].large),
            (2., 2., 4., 3.)
        );
    }
    #[test]
    #[should_panic]
    fn issue_month_cannot_leak_into_features() {
        count(
            &[Mark {
                month: 24000,
                cell: 0,
                mag: 5.,
            }],
            2000,
            1,
        );
    }
}
