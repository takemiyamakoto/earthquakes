//! A conditional angular likelihood at a fixed distance ring. Each class
//! normalizes separately before mixing. Only training observes a delay,
//! a radius or an occupied tile.
use super::*;

const D: usize = 8;
type Row = [f64; D];

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub(super) struct RadialLaw {
    // [rapid or diffuse][ring][inner or outer half by radius].
    bins: [[[f64; 2]; 5]; 2],
    radius_sum: [[f64; 2]; 5],
}
impl RadialLaw {
    pub(super) fn observe(&mut self, s: &Start, rapid: f64) {
        let r = ring(s.label);
        assert!(s.radius.is_finite() && (0.0..=100.000001).contains(&s.radius));
        let bin = usize::from(s.radius >= 20. * r as f64 + 10.);
        self.bins[0][r][bin] += rapid;
        self.bins[1][r][bin] += 1. - rapid;
        self.radius_sum[r][bin] += s.radius;
    }

    // Two radial bins and two angular Gauss points per tile. The nodes
    // come from previous slope years only. Add eight cases of uniform area
    // per component to stabilize weights and conditional mean radii.
    pub(super) fn nodes(&self) -> [Nodes; 5] {
        std::array::from_fn(|r| {
            let k = RINGS[r + 1] - RINGS[r];
            let (sin, cos) = (std::f64::consts::PI / (3_f64.sqrt() * k as f64)).sin_cos();
            let lo = 20. * r as f64;
            let f = (lo + 5.) / (2. * lo + 20.);
            let pseudo = [8. * f, 8. * (1. - f)];
            let radius = std::array::from_fn(|i| {
                let a = lo + i as f64 * 10.;
                let b = a + 10.;
                let mean = 2. * (b.powi(3) - a.powi(3)) / (3. * (b * b - a * a));
                let n = self.bins[0][r][i] + self.bins[1][r][i];
                (2. * pseudo[i] * mean + self.radius_sum[r][i]) / (n + 2. * pseudo[i])
            });
            let inner = self
                .bins
                .map(|c| (c[r][0] + pseudo[0]) / (c[r][0] + c[r][1] + 8.));
            Nodes {
                radius,
                inner,
                sin,
                cos,
            }
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Nodes {
    radius: [f64; 2],
    inner: [f64; 2],
    sin: f64,
    cos: f64,
}

#[derive(Clone, Copy)]
pub(super) struct Tile {
    points: [Row; 4],
    inner: [f64; 2],
}

// Opposite azimuths have identical axial features, and opposite signed
// features. Evaluate both directions even when a surface clips at 0 or
// 700 km. This avoids treating curvature as a preference for a polarity.
impl Nodes {
    pub(super) fn tile(&self, s: &Start, patch: Field, start: Field, i: usize) -> Tile {
        let [dx, dy] = s.offsets[i].map(f64::from);
        let scale = 1. / dx.hypot(dy).max(1e-8);
        let m = ((s.mag - 5.3) / 0.8).clamp(-1., 2.);
        let q = f64::from(start.shared_reliability * start.support).sqrt();
        let mut points = [[0.; D]; 4];
        for (j, sin) in [self.sin, -self.sin].into_iter().enumerate() {
            let e = (dx * self.cos - dy * sin) * scale;
            let n = (dy * self.cos + dx * sin) * scale;
            let projected = |x: f32, y: f32| f64::from(x) * e + f64::from(y) * n;
            let contrast = squash(projected(start.residual_east, start.residual_north), 0.08);
            let axial = |x: f32, y: f32| {
                let norm = f64::from(x).powi(2) + f64::from(y).powi(2);
                (2. * projected(x, y).powi(2) - norm) / (norm + 0.04)
            };
            let axis_change =
                axial(start.east, start.north) - axial(start.shared_east, start.shared_north);
            for (l, km) in self.radius.into_iter().enumerate() {
                // Rotate and rescale the cell-frame ray to the actual
                // tile center, a local tangent approximation within 100 km.
                let step = [(km * e) as f32, (km * n) as f32];
                let plus = patch.tile(s.origin, step);
                let minus = patch.tile(s.origin, step.map(|x| -x));
                let shared = 0.5 * f64::from(plus.shared_depth - minus.shared_depth);
                let diff = 0.5 * f64::from(plus.residual_depth - minus.residual_depth);
                let delta = squash(diff, 5.);
                let alignment = squash((shared + diff).abs() - shared.abs(), 5.);
                points[2 * l + j] = [
                    axis_change,
                    contrast.abs(),
                    alignment,
                    alignment * m,
                    contrast,
                    delta,
                    delta * m,
                    delta * (km / 50. - 1.),
                ]
                .map(|v| q * v);
            }
        }
        Tile {
            points,
            inner: self.inner,
        }
    }
}

impl Tile {
    // At zero coefficients the derivative of the log of an integrated
    // likelihood is the weighted average of the feature vectors.
    pub(super) fn score(&self, class: usize) -> Row {
        let a = 0.5 * self.inner[class];
        std::array::from_fn(|j| {
            a * (self.points[0][j] + self.points[1][j])
                + (0.5 - a) * (self.points[2][j] + self.points[3][j])
        })
    }

    // Integrate the positive likelihood ratio, not the log ratio. Adding
    // the perturbation to one preserves an exact identity at zero slope.
    fn ratio(&self, class: usize, b: Row, weights: [f64; 2]) -> f64 {
        let v = self.points.map(|x| {
            let mut axis = 0.;
            let mut polarity = 0.;
            for j in 0..4 {
                axis += b[j] * x[j];
                polarity += b[j + 4] * x[j + 4];
            }
            (weights[0] * axis + weights[1] * polarity)
                .clamp(-0.15, 0.15)
                .exp()
                - 1.
        });
        let a = 0.5 * self.inner[class];
        1. + a * (v[0] + v[1]) + (0.5 - a) * (v[2] + v[3])
    }
}

// A track record for one ring and one angular family. The score for a
// gate year always uses slopes from prior years. Each represented sector
// has one vote, as does each earlier gate year.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub(super) struct Evidence {
    sectors: [f64; 6],
    years: usize,
    wins: usize,
}

impl Evidence {
    fn observe(&mut self, gain: [f64; 6]) {
        self.years += 1;
        self.wins += usize::from(gain.iter().sum::<f64>() > 1e-12);
        for (total, d) in self.sectors.iter_mut().zip(gain) {
            *total += d;
        }
    }

    fn strength(self) -> f64 {
        let regions = self.sectors.iter().filter(|x| x.abs() > 1e-12).count();
        let positive = self.sectors.iter().filter(|&&x| x > 1e-12).count();
        let total = self.sectors.iter().sum::<f64>();
        if self.wins < 2 || positive < 2 || total <= 1e-12 {
            return 0.1;
        }
        let years = self.wins as f64 / self.years as f64;
        let share = positive as f64 / regions as f64;
        let concentration = total / self.sectors.iter().map(|d| d.abs()).sum::<f64>();
        0.1 + 0.9 * years * share * concentration
    }
}

#[derive(Default)]
pub(super) struct Review {
    gain: [[[f64; 6]; 2]; 5],
    count: [usize; 5],
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub(super) struct Angles {
    law: RadialLaw,
    bearing: [Row; 2],
    evidence: [[Evidence; 2]; 5],
    fifth: Row,
    fifth_cases: usize,
    fifth_xx: [Row; D],
    fifth_xy: Row,
}

pub(super) struct Update {
    nodes: [Nodes; 5],
    law: RadialLaw,
    equations: [Moments<D>; 2],
}

impl Update {
    pub(super) fn new(model: &Angles) -> Self {
        Self {
            nodes: model.law.nodes(),
            law: model.law,
            equations: std::array::from_fn(|_| Moments::new()),
        }
    }
    pub(super) fn observe(&mut self, s: &Start, patch: Field, p: &[f64], rapid: f64) {
        let r = ring(s.label);
        let (lo, hi) = (RINGS[r], RINGS[r + 1]);
        let mut rows = [[[0.; D]; 36]; 2];
        let start = patch.at(s.origin);
        for j in lo..hi {
            let t = self.nodes[r].tile(s, patch, start, j);
            for (c, x) in rows.iter_mut().enumerate() {
                x[j - lo] = t.score(c);
            }
        }
        for (c, w) in [rapid, 1. - rapid].into_iter().enumerate() {
            self.equations[c].weighted(&rows[c][..hi - lo], &p[lo..hi], s.label - lo, w);
        }
        self.law.observe(s, rapid);
    }
    pub(super) fn finish(self, model: &mut Angles, ratio: f64) {
        model.law = self.law;
        for (eq, b) in self.equations.iter().zip(&mut model.bearing) {
            eq.pool(b, [24., 28., 28., 40., 36., 36., 55., 55.], ratio);
        }
    }
}

impl Angles {
    pub(super) fn nodes(&self) -> [Nodes; 5] {
        self.law.nodes()
    }

    // The two classes are individually normalized against the common
    // bearing distribution. The prior mixture given a candidate ring uses
    // no lag. A review evaluates each family separately at unit strength.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ring(
        &self,
        s: &Start,
        patch: Field,
        r: usize,
        node: Nodes,
        rapid: f64,
        q: &mut [f64],
        mut review: Option<&mut Review>,
    ) {
        let start = patch.at(s.origin);
        let total = q.iter().sum::<f64>();
        let mut ratios = [[[1.; 36]; 2]; 3];
        let weights = [self.evidence[r].map(Evidence::strength), [1., 0.], [0., 1.]];
        let take = if review.is_some() { 3 } else { 1 };
        for j in 0..q.len() {
            let tile = node.tile(s, patch, start, RINGS[r] + j);
            for mode in 0..take {
                for c in 0..2 {
                    ratios[mode][c][j] = tile.ratio(c, self.bearing[c], weights[mode]);
                }
            }
        }
        for mode in (0..take).rev() {
            let z = ratios[mode].map(|a| q.iter().zip(a).map(|(p, v)| p * v).sum::<f64>() / total);
            let gain = |j: usize| {
                let a = ratios[mode][0][j] / z[0];
                let b = ratios[mode][1][j] / z[1];
                b + rapid * (a - b)
            };
            if mode == 0 {
                for (j, u) in q.iter_mut().enumerate() {
                    *u *= gain(j);
                }
            } else if let Some(check) = review.as_deref_mut() {
                check.gain[r][mode - 1][s.sector] += gain(s.label - RINGS[r]).ln();
                if mode == 1 {
                    check.count[r] += 1;
                }
            }
        }
    }

    pub(super) fn accept(&mut self, review: Review) {
        for r in 0..5 {
            if review.count[r] != 0 {
                for j in 0..2 {
                    self.evidence[r][j].observe(review.gain[r][j]);
                }
            }
        }
    }
}

// Choose the fifth tile after the joint distribution has been issued.
// Keep the four leaders and all tiles outside ranks five to seven fixed.
fn window(p: &[f64]) -> [usize; 5] {
    let mut ids: [usize; N] = std::array::from_fn(|i| i);
    let order = |i: &usize, j: &usize| p[*j].total_cmp(&p[*i]).then(i.cmp(j));
    ids.select_nth_unstable_by(7, order);
    ids[..7].sort_unstable_by(order);
    ids[3..8].try_into().unwrap()
}

fn boundary_change(p: &mut [f64], window: [usize; 5], corrections: [f64; 3]) {
    let [above, i, j, k, below] = window;
    let ids = [i, j, k];
    let old = ids.map(|t| p[t]);
    let new: [f64; 3] = std::array::from_fn(|a| old[a] * corrections[a].clamp(-0.12, 0.12).exp());
    let ratio = old.iter().sum::<f64>() / new.iter().sum::<f64>();
    let delta: [f64; 3] = std::array::from_fn(|a| new[a] * ratio - old[a]);
    let mut step = 1_f64;
    for j in 0..3 {
        let limit = if delta[j] > 0. { p[above] } else { p[below] };
        if delta[j] != 0. {
            step = step.min(0.999 * (limit - old[j]) / delta[j]);
        }
    }
    for a in 0..3 {
        p[ids[a]] += step * delta[a];
    }
}

impl Angles {
    fn boundary_inputs(
        &self,
        s: &Start,
        patch: Field,
        prior: &[f64],
        p: &[f64],
        cells: [usize; 5],
    ) -> [Row; 3] {
        let start = patch.at(s.origin);
        let nodes = self.nodes();
        std::array::from_fn(|j| {
            let i = cells[j + 1];
            let r = ring(i);
            let tile = nodes[r].tile(s, patch, start, i);
            let a = tile.score(0);
            let b = tile.score(1);
            let [axis, signed] = self.evidence[r].map(Evidence::strength);
            let mut x: Row = std::array::from_fn(|k| {
                let w = if k < 4 { axis } else { signed };
                w * (b[k] + s.competition * (a[k] - b[k]))
            });
            // How much did this tile move during distance/bearing
            // recalibration? Use only interactions with geometry.
            let change = squash((p[i] / prior[i]).ln(), 0.08);
            x[3] = x[0] * change;
            x[7] = x[5] * change;
            x
        })
    }

    pub(super) fn fit_fifth(
        &mut self,
        starts: &[Start],
        fields: &[Field],
        prior: &[f64],
        issued: &[f64],
    ) {
        let mut eq = Moments {
            xx: self.fifth_xx,
            xy: self.fifth_xy,
        };
        for ((s, p), base) in starts
            .iter()
            .zip(issued.chunks_exact(N))
            .zip(prior.chunks_exact(N))
        {
            let f = fields[s.cell];
            if f.support == 0. {
                continue;
            }
            let cells = window(p);
            if let Some(y) = cells[1..4].iter().position(|&v| v == s.label) {
                let x = self.boundary_inputs(s, f, base, p, cells);
                let q: [f64; 3] = std::array::from_fn(|j| p[cells[j + 1]]);
                eq.multinomial(&x, &q, y);
                self.fifth_cases += 1;
            }
        }
        self.fifth = ridge(eq.xx, eq.xy, [0.75; D]);
        self.fifth_xx = eq.xx;
        self.fifth_xy = eq.xy;
    }

    pub(super) fn refine(
        &self,
        starts: &[Start],
        fields: &[Field],
        prior: &[f64],
        combined: &mut [f64],
    ) {
        assert_eq!(prior.len(), combined.len());
        assert_eq!(prior.len(), starts.len() * N);
        if self.fifth_cases == 0 {
            return;
        }
        for ((s, p), base) in starts
            .iter()
            .zip(combined.chunks_exact_mut(N))
            .zip(prior.chunks_exact(N))
        {
            let f = fields[s.cell];
            if f.support == 0. {
                continue;
            }
            let cells = window(p);
            let rows = self.boundary_inputs(s, f, base, p, cells);
            let correction = rows.map(|row| dot(row, self.fifth));
            boundary_change(p, cells, correction);
        }
    }
}

#[cfg(test)]
impl Angles {
    pub(super) fn same_bearing(&self, other: &Self) -> bool {
        self.bearing == other.bearing
    }
    pub(super) fn mock_polarity(&mut self, slope: f64) {
        self.bearing[0][5] = slope;
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{field, prior, start};
    use super::*;

    #[test]
    fn opposite_directions_reverse_polarity_and_preserve_orientation() {
        let mut f = field();
        f.depth = 5.;
        f.east = 2.; // Force clipping at the shallow end.
        let s = start(0).blind();
        let nodes = Angles::default().nodes();
        let z = f.at(s.origin);
        let a = nodes[0].tile(&s, f, z, 0).score(0);
        let b = nodes[0].tile(&s, f, z, 2).score(0);
        assert!(a[0].abs() > 0.001 && a[5].abs() > 0.001);
        for k in 0..4 {
            assert!((a[k] - b[k]).abs() < 1e-10);
            assert!((a[k + 4] + b[k + 4]).abs() < 1e-10);
        }
        let flat = f.shared();
        assert_eq!(
            nodes[0].tile(&s, flat, flat.at(s.origin), 0).score(0),
            [0.; D]
        );
    }

    #[test]
    fn lag_separates_rapid_and_diffuse_fits_but_is_hidden_at_issue() {
        let mut model = Roll::default();
        let mut samples = vec![];
        for _ in 0..48 {
            samples.push(Start {
                lag: 0.01,
                radius: 4.,
                ..start(0)
            });
            samples.push(Start {
                lag: 25.,
                radius: 17.,
                ..start(2)
            });
        }
        let f = [field()];
        model.fit_year(&samples, &f, &vec![0.01; samples.len() * N]);
        let nodes = model.angles.nodes();
        assert!(nodes[0].inner[0] > nodes[0].inner[1]);
        assert!(nodes[0].radius[0] < 5. && nodes[0].radius[1] > 16.);
        let rapid = Start {
            competition: 0.95,
            ..samples[1]
        };
        let diffuse = Start {
            competition: 0.05,
            ..samples[0]
        };
        let probs = |s| model.direction(&[s], &f, &[0.01; N]);
        let a = probs(rapid.blind());
        let b = probs(diffuse.blind());
        assert_eq!(a, probs(rapid));
        assert_eq!(b, probs(diffuse));
        assert!(a[0] / a[2] > b[0] / b[2]);
        for (v, w) in masses(&a).into_iter().zip(masses(&b)) {
            assert!((v - w).abs() < 1e-12);
        }
    }

    #[test]
    fn integrate_likelihood_over_position_before_taking_logs() {
        let t = Tile {
            points: [[0.1; D], [-0.1; D], [0.; D], [0.; D]],
            inner: [0.75, 0.25],
        };
        let mut b = [0.; D];
        b[0] = 1.;
        assert_eq!(t.score(0), [0.; D]);
        let v = t.ratio(0, b, [1., 1.]);
        assert!(v > 1.);
        assert!((v - (0.75 * 0.1_f64.cosh() + 0.25)).abs() < 1e-12);
        assert!(t.ratio(1, b, [1., 1.]) < v);
    }

    #[test]
    fn strong_effects_require_repeatable_years_and_regions() {
        let mut model = Angles::default();
        let mut review = Review::default();
        review.count[4] = 10;
        review.gain[4][1][2] = 0.02;
        model.accept(review);
        assert_eq!(model.evidence[4][1].strength(), 0.1);
        let mut review = Review::default();
        review.count[4] = 10;
        review.gain[4][1][2] = 0.04;
        model.accept(review);
        assert_eq!(model.evidence[4][1].strength(), 0.1);
        let mut review = Review::default();
        review.count[4] = 10;
        review.gain[4][1][4] = 0.02;
        model.accept(review);
        assert_eq!(model.evidence[4][1].strength(), 1.);
        assert_eq!(model.evidence[0][1].strength(), 0.1);
        assert_eq!(model.evidence[4][0].strength(), 0.1);
        let mut review = Review::default();
        review.count[4] = 10;
        review.gain[4][1][3] = -0.12;
        model.accept(review);
        assert_eq!(model.evidence[4][1].strength(), 0.1);
    }

    #[test]
    fn fifth_place_exchange_keeps_four_leaders_tail_and_total_mass() {
        let mut p = prior();
        let before = p.clone();
        let cells = window(&p);
        assert_eq!(cells, [96, 95, 94, 93, 92]);
        boundary_change(&mut p, cells, [-0.1, 0.1, 0.]);
        let after = window(&p);
        assert_eq!(after[0], 96);
        assert_eq!(after[1], 94);
        assert_eq!(after[4], 92);
        assert_eq!(&before[..93], &p[..93]);
        assert_eq!(&before[96..], &p[96..]);
        assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-12);
        assert_eq!(window(&[0.01; N]), [3, 4, 5, 6, 7]);
    }

    #[test]
    fn rank_fit_uses_issued_candidates_and_ignores_outcome_at_replay() {
        let mut model = Angles::default();
        let p = prior();
        let mut issued = p.clone();
        issued.swap(95, 12);
        let f = [field()];
        model.fit_fifth(&[start(95)], &f, &p, &issued);
        assert_eq!(model.fifth_cases, 0);
        model.fit_fifth(&[start(12)], &f, &p, &issued);
        assert_eq!(model.fifth_cases, 1);
        let mut next = issued.clone();
        let mut blind = issued.clone();
        model.refine(&[start(11)], &f, &p, &mut next);
        model.refine(&[start(12).blind()], &f, &p, &mut blind);
        assert_eq!(next, blind);
        assert!(next[12] > issued[12]);
    }
}
