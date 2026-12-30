//! Local tangent planes on the independent Slab2 grid (Hayes et al., 2018,
//! doi:10.5066/F7PV6JNV). Geometry and support depend only on lat/lon.
use crate::{verified, Error};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

const RADIUS: f64 = 6371.;
const STEP: f64 = 0.2;
const DIGEST: &str = "168867d46944d20059ec33693e2602a5637fe8016cac5fbe37cdb8247dfbb467";
type Node = (i32, i32);

#[derive(Debug, Clone)]
pub struct Frame {
    pub id: String,
    pub depth_km: f64,    // down from sea level
    pub normal: [f64; 3], // up-facing, components up, south, east
    /// Vertical RMS of the supporting corners about the local tangent.
    /// Describes local curvature, not uncertainty in the original map.
    pub rms_km: f64,
    /// Two or more independently mapped surfaces cover this location.
    pub overlap: bool,
}

pub struct Slabs(BTreeMap<Node, Vec<(String, f64)>>);

fn wrap(x: i32) -> i32 {
    (x + 900).rem_euclid(1800) - 900
}

/// Include all adjacent cells at a grid line. Decimal lattice coordinates
/// may be a few ulps to either side of an integer.
fn cells(degrees: f64) -> impl Iterator<Item = (i32, f64)> {
    let x = degrees / STEP;
    let n = x.round() as i32;
    let on_line = (x - f64::from(n)).abs() < 1e-9;
    let j = x.floor() as i32;
    let first = if on_line {
        (n, 0.)
    } else {
        (j, x - f64::from(j))
    };
    std::iter::once(first).chain(on_line.then_some((n - 1, 1.)))
}

struct Cell {
    x: f64,      // fractional distance east from the southwest corner
    y: f64,      // fractional distance north
    z: [f64; 4], // southwest, southeast, northwest, northeast
}

impl Cell {
    /// Bilinear depth and its two derivatives in km per grid increment.
    fn tangent(&self) -> [f64; 3] {
        let [a, b, c, d] = self.z;
        let cross = a - b - c + d;
        [
            a + self.x * (b - a) + self.y * (c - a) + self.x * self.y * cross,
            b - a + self.y * cross,
            c - a + self.x * cross,
        ]
    }
}

fn fit(id: &str, cells: &[Cell], lat: f64) -> Option<Frame> {
    // On a cell boundary adjacent complete cells share depth. Average their
    // one-sided derivatives to avoid choosing a side by rounding.
    let n = cells.len() as f64;
    let mut mean = [0.; 3];
    for c in cells {
        for (v, x) in mean.iter_mut().zip(c.tangent()) {
            *v += x / n;
        }
    }
    let [depth_km, dx, dy] = mean;
    if depth_km <= 0. {
        return None;
    }
    let mut ss = 0.;
    for c in cells {
        for (z, (x, y)) in
            c.z.into_iter()
                .zip([(0., 0.), (1., 0.), (0., 1.), (1., 1.)])
        {
            let predicted = depth_km + dx * (x - c.x) + dy * (y - c.y);
            ss += (z - predicted).powi(2);
        }
    }
    let km = (RADIUS - depth_km) * STEP.to_radians();
    let east = dx / (km * lat.to_radians().cos());
    let south = -dy / km;
    let length = (1. + south * south + east * east).sqrt();
    Some(Frame {
        id: id.to_owned(),
        depth_km,
        normal: [1., south, east].map(|x| x / length),
        rms_km: (ss / (4. * n)).sqrt(),
        overlap: false,
    })
}

impl Slabs {
    pub fn read(root: &Path) -> Result<Self, Error> {
        let bytes = verified(
            &root.join("data/reference/slab2.csv"),
            &json!({"bytes":1307348,"sha256":DIGEST}),
        )?;
        Self::parse(std::str::from_utf8(&bytes)?)
    }

    fn parse(text: &str) -> Result<Self, Error> {
        let mut lines = text.lines();
        if lines.next() != Some("slab,latitude,longitude,depth") {
            return Err("unexpected Slab2 header".into());
        }
        let mut samples = BTreeMap::<(Node, &str), Vec<f64>>::new();
        for line in lines {
            let mut cols = line.split(',');
            let (Some(id), Some(y), Some(x), Some(d), None) = (
                cols.next(),
                cols.next(),
                cols.next(),
                cols.next(),
                cols.next(),
            ) else {
                return Err("malformed Slab2 row".into());
            };
            let y = (y.parse::<f64>()? / STEP).round() as i32;
            let x = wrap((x.parse::<f64>()? / STEP).round() as i32);
            samples.entry(((y, x), id)).or_default().push(d.parse()?);
        }
        let mut nodes = BTreeMap::<Node, Vec<(String, f64)>>::new();
        for ((node, id), mut depths) in samples {
            // derive.py maps up to nine nearby 0.02° samples onto a single
            // node for hin, man, mue, pam and puy. Use one median per slab.
            depths.sort_unstable_by(f64::total_cmp);
            let depth = (depths[(depths.len() - 1) / 2] + depths[depths.len() / 2]) / 2.;
            nodes.entry(node).or_default().push((id.to_owned(), depth));
        }
        Ok(Self(nodes))
    }

    pub fn at(&self, lat: f64, lon: f64) -> Option<Frame> {
        if !(-90. ..90.).contains(&lat) || !lon.is_finite() {
            return None;
        }
        let mut support = BTreeMap::<&str, Vec<Cell>>::new();
        for (j, y) in cells(lat) {
            for (i, x) in cells(lon.rem_euclid(360.)) {
                let Some(nodes) = self.0.get(&(j, wrap(i))) else {
                    continue;
                };
                for (id, a) in nodes {
                    let get = |r, c| {
                        self.0
                            .get(&(r, wrap(c)))?
                            .iter()
                            .find(|(key, _)| key == id)
                            .map(|(_, z)| *z)
                    };
                    // Never cross a mask hole or borrow a corner from
                    // another slab. All candidates enclose the query.
                    if let (Some(b), Some(c), Some(d)) =
                        (get(j, i + 1), get(j + 1, i), get(j + 1, i + 1))
                    {
                        support.entry(id).or_default().push(Cell {
                            x,
                            y,
                            z: [*a, b, c, d],
                        });
                    }
                }
            }
        }
        // The shallowest surface wins a tie in horizontal coverage, with
        // deterministic slab-code order for equal depths. Flag every tie.
        let mut frames = support.into_iter().filter_map(|(id, c)| fit(id, &c, lat));
        let mut chosen = frames.next()?;
        for other in frames {
            if other.depth_km < chosen.depth_km {
                chosen = other
            }
            chosen.overlap = true;
        }
        Some(chosen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &str) -> Slabs {
        Slabs::parse(&format!("slab,latitude,longitude,depth\n{rows}")).unwrap()
    }

    #[test]
    fn plane_signs_units_and_dateline() {
        let slabs = grid("abc,60,179.8,10\nabc,60,-180,14\nabc,60.2,179.8,8\nabc,60.2,-180,12");
        for lon in [179.9, -180.1, 539.9] {
            let frame = slabs.at(60.1, lon).unwrap();
            let [u, s, e] = frame.normal;
            let km = (RADIUS - 11.) * STEP.to_radians();
            assert!((frame.depth_km - 11.).abs() < 1e-10 && frame.rms_km < 1e-10);
            assert!(u > 0. && (u * u + s * s + e * e - 1.).abs() < 1e-12);
            assert!((s / u - 2. / km).abs() < 1e-10);
            assert!((e / u - 4. / (km * 60.1_f64.to_radians().cos())).abs() < 1e-10);
            assert!(!frame.overlap);
        }
        assert_eq!(slabs.at(60., 180.).unwrap().depth_km, 14.);
        assert!(slabs.at(60., -179.99).is_none());
        assert!(slabs.at(60.21, 179.95).is_none());
    }

    #[test]
    fn no_extrapolation_across_gaps_or_blending_of_grids() {
        let cells = "a,0,0,20\na,0,0.2,20\na,0.2,0,20\nb,0.2,0.2,50";
        assert!(grid(cells).at(0.1, 0.1).is_none());
        let slabs = grid(&format!(
            "{cells}\na,0.2,0.2,19\na,0.2,0.2,20\na,0.2,0.2,90\nb,0,0,50\nb,0.2,0,50\nb,0,0.2,50"
        ));
        let f = slabs.at(0.1, 0.1).unwrap();
        assert!(f.overlap && f.id == "a");
        assert_eq!(f.depth_km, 20.);
        assert_eq!(f.normal, [1., 0., 0.]);
    }

    #[test]
    fn averaged_edge_slope_and_tangent_misfit() {
        let slabs =
            grid("a,0,0,20\na,0,0.2,21\na,0,0.4,24\na,0.2,0,20\na,0.2,0.2,21\na,0.2,0.4,24");
        let f = slabs.at(0.1, 0.2).unwrap();
        assert!((f.rms_km - 0.5_f64.sqrt()).abs() < 1e-10);
        let [z, x, y] = Cell {
            x: 0.5,
            y: 0.5,
            z: [10., 10., 10., 14.],
        }
        .tangent();
        assert_eq!([z, x, y], [11., 2., 2.]);
    }

    #[test]
    fn pinned_reference_cells() {
        let slabs = Slabs::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
        let japan = slabs.at(38.3, 142.5).unwrap();
        assert_eq!(japan.id, "kur");
        assert!(!japan.overlap && japan.normal[2] < 0.);
        assert!((japan.depth_km - 29.775).abs() < 1e-9);
        let two = slabs.at(35.5, 139.5).unwrap();
        assert!(two.overlap && two.id == "ryu");
        let chile = slabs.at(-37.5, -73.1).unwrap();
        assert!(chile.id == "sam" && chile.normal[2] > 0.);
        assert!(slabs.at(0., 0.).is_none());
    }
}
