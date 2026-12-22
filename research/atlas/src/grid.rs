//! Equal-area cells and fast kernel sums over them.
use crate::geo::{unit, R};
use curved_patches::{dot, V3};

pub struct Grid {
    pub centers: Vec<V3>,
    pub latlon: Vec<[f64; 2]>,
    rings: Vec<(f64, usize, usize)>,
}

impl Grid {
    /// The occurrence study's construction, at any resolution.
    pub fn new(bands: usize) -> Self {
        let widths: Vec<usize> = (0..bands)
            .map(|i| {
                (2. * bands as f64 * (std::f64::consts::PI * (i as f64 + 0.5) / bands as f64).sin())
                    .round() as usize
            })
            .collect();
        let size: usize = widths.iter().sum();
        let (mut centers, mut latlon, mut rings) = (vec![], vec![], vec![]);
        for w in widths {
            let start = centers.len();
            let lat = ((2 * start + w) as f64 / size as f64 - 1.)
                .asin()
                .to_degrees();
            rings.push((lat, start, w));
            for j in 0..w {
                let lon = 360. * (j as f64 + 0.5) / w as f64 - 180.;
                centers.push(unit(lat, lon));
                latlon.push([lat, lon]);
            }
        }
        Self {
            centers,
            latlon,
            rings,
        }
    }
    pub fn len(&self) -> usize {
        self.centers.len()
    }
    pub fn km(&self) -> f64 {
        (4. * std::f64::consts::PI * R * R / self.len() as f64).sqrt()
    }
    pub fn index(&self, lat: f64, lon: f64) -> usize {
        let n = self.len();
        let y = ((n as f64 * (1. + lat.to_radians().sin()) / 2.) as usize).min(n - 1);
        let (_, start, w) = self.rings[self.rings.partition_point(|r| r.1 <= y) - 1];
        let wrapped = (lon + 180.).rem_euclid(360.);
        start + ((wrapped * w as f64 / 360.) as usize).min(w - 1)
    }
    /// Visit every cell with its center within `km` of a point.
    pub fn near(&self, lat: f64, lon: f64, km: f64, mut visit: impl FnMut(usize, f64)) {
        let p = unit(lat, lon);
        let angle = km / R;
        let cut = angle.min(std::f64::consts::PI).cos();
        for &(ring, start, w) in &self.rings {
            if (ring - lat).abs().to_radians() > angle {
                continue;
            }
            // Longitude half-width of the cap on this ring.
            let (a, b) = (ring.to_radians(), lat.to_radians());
            let c = (cut - a.sin() * b.sin()) / (a.cos() * b.cos()).max(1e-12);
            let half = if c <= -1. {
                180.
            } else {
                c.min(1.).acos().to_degrees()
            };
            let step = 360. / w as f64;
            let span = ((half / step) as i64 + 2).min(w as i64 / 2);
            let mid = (((lon + 180.).rem_euclid(360.)) / step) as i64;
            let last = if 2 * span + 1 > w as i64 {
                mid - span + w as i64 - 1
            } else {
                mid + span
            };
            for k in mid - span..=last {
                let i = start + k.rem_euclid(w as i64) as usize;
                let d = dot(p, self.centers[i]);
                if d >= cut {
                    visit(i, R * d.min(1.).acos());
                }
            }
        }
    }
}

/// Add a Gaussian of unit mass per event, normalized over the grid cells.
pub fn deposit(grid: &Grid, field: &mut [f64], lat: f64, lon: f64, h: f64, weight: f64) {
    let mut cells = vec![];
    let mut sum = 0.;
    grid.near(lat, lon, 3.5 * h + grid.km(), |i, d| {
        let w = (-0.5 * (d / h).powi(2)).exp();
        sum += w;
        cells.push((i, w));
    });
    for (i, w) in cells {
        field[i] += weight * w / sum;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::arc;
    #[test]
    fn neighbor_queries_match_a_full_scan_including_poles_and_the_dateline() {
        let g = Grid::new(60);
        for (lat, lon, km) in [
            (0., 180., 700.),
            (89., 10., 900.),
            (-90., 0., 400.),
            (47., -179.9, 350.),
            (-62., 33., 1500.),
        ] {
            let mut found = vec![];
            g.near(lat, lon, km, |i, _| found.push(i));
            found.sort();
            let p = unit(lat, lon);
            let all: Vec<usize> = (0..g.len())
                .filter(|&i| arc(p, g.centers[i]) <= km)
                .collect();
            assert_eq!(found, all, "{lat} {lon}");
        }
        for i in (0..g.len()).step_by(37) {
            let [lat, lon] = g.latlon[i];
            assert_eq!(g.index(lat, lon), i);
        }
    }
    #[test]
    fn deposited_mass_is_conserved() {
        let g = Grid::new(60);
        let mut f = vec![0.; g.len()];
        deposit(&g, &mut f, -89.5, 0., 300., 2.);
        deposit(&g, &mut f, 10., 179.99, 5., 1.);
        assert!((f.iter().sum::<f64>() - 3.).abs() < 1e-9);
    }
}
