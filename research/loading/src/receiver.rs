//! Local mechanical sensitivities on the existing plane-layer solution.
//! Basis up, south, east. Stress in kPa, positive in tension.
use crate::background::Estimate;
use crate::coupled::{traction, Resolved, FRICTION};
use crate::crust::Layer;
use crate::elastic::Tensor;
use crate::hankel::{Transfer, Waves};
use crate::slab::Frame;
use crate::Event;
use curved_patches::{dot, norm, scale, sub, V3};
use num_complex::Complex64 as C;

const AXES: [V3; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
const COMPONENTS: [(usize, usize); 6] = [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)];

/// Same Poisson ratio on each side of a welded tangent plane. Continuity
/// of traction σn and in-plane strain PεP fixes the stress on the other
/// side. For P = I−nnᵀ, the increment is (r−1)[PσP−ν/(1−ν) (nᵀσn)P].
/// This is a local substitution, with no scattering back into the host.
fn bonded(s: Tensor, n: V3, nu: f64, ratio: f64) -> Tensor {
    let t = AXES.map(|a| traction(s, a, n));
    let q = dot(n, t);
    let c = nu / (1. - nu) * q;
    std::array::from_fn(|k| {
        let (i, j) = COMPONENTS[k];
        let tangent = s[k] - t[i] * n[j] - n[i] * t[j] + q * n[i] * n[j];
        let projection = AXES[i][j] - n[i] * n[j];
        s[k] + (ratio - 1.) * (tangent - c * projection)
    })
}

#[derive(Clone, Copy)]
pub struct Inclusion {
    normal: V3,
    nu: f64,
    inward: f64,
}

impl Inclusion {
    /// z is below the local rock surface, elevation positive above sea
    /// level. The flat control changes only the mechanical normal.
    pub fn new(frame: Option<&Frame>, profile: &[Layer], z: f64, elevation: f64) -> Option<Self> {
        let frame = frame.filter(|f| !f.overlap)?;
        let inward = (z - elevation - frame.depth_km) * frame.normal[0];
        let mut bottom = 0.;
        let host = profile
            .iter()
            .find(|l| {
                bottom += l.thickness_km;
                z < bottom
            })
            .expect("column ends in a half-space");
        Some(Self {
            normal: frame.normal,
            nu: host.nu,
            inward,
        })
    }

    pub fn inside(&self, thickness: f64) -> bool {
        (0. ..thickness).contains(&self.inward)
    }

    pub(crate) fn adjust(self, s: Tensor, ratio: f64) -> Tensor {
        bonded(s, self.normal, self.nu, ratio)
    }

    pub fn flat(self) -> Self {
        Self {
            normal: AXES[0],
            ..self
        }
    }
}

/// Alternative to the local jump. Split the entire host column at the
/// two vertical intersections of a slab of prescribed normal thickness.
/// Keep the original ν and all existing interfaces. The solver treats
/// these boundaries as horizontal, including those added in the mantle.
pub fn insert_layer(
    profile: &[Layer],
    frame: &Frame,
    elevation: f64,
    thickness: f64,
    ratio: f64,
) -> Vec<Layer> {
    let top = frame.depth_km + elevation;
    let base = top + thickness / frame.normal[0];
    let mut out = Vec::with_capacity(profile.len() + 2);
    let mut start = 0.;
    for &rock in profile {
        let end = start + rock.thickness_km;
        for stop in [top, base, end] {
            if stop <= start || stop > end {
                continue;
            }
            let factor = if start >= top && start < base {
                ratio
            } else {
                1.
            };
            out.push(Layer {
                thickness_km: stop - start,
                shear_gpa: rock.shear_gpa * factor,
                ..rock
            });
            start = stop;
        }
    }
    out
}

#[derive(Clone, Copy)]
pub enum Projection {
    Catalog,
    Aligned,
    Preferred,
}

/// A constant background stress cancels in the time contrast on a fixed
/// slip vector. Its direction enters the derivative of shear magnitude.
pub struct Fault {
    planes: [V3; 2],
    directions: Option<[V3; 2]>,
    preference: f64,
}

impl Fault {
    /// In-plane shear perpendicular to slip, in Pa, for both possible
    /// fault planes. Only its magnitude or square has an invariant sign
    /// convention under joint reversal of normal and slip.
    pub(crate) fn transverse(
        &self,
        host: &Transfer,
        slab: Option<Inclusion>,
        ratio: f64,
    ) -> [Waves; 2] {
        let [a, b] = self.planes;
        let axis = curved_patches::cross(a, b);
        let axis = scale(axis, 1. / norm(axis));
        let across = [axis, scale(axis, -1.)];
        std::array::from_fn(|p| {
            std::array::from_fn(|i| {
                let s = host.stress[i];
                let project = |u| {
                    let solid = slab.map_or(u, |f| bonded(u, f.normal, f.nu, ratio));
                    traction(solid, self.planes[p], across[p])
                };
                1000. * C::new(project(s.map(|z| z.re)), project(s.map(|z| z.im)))
            })
        })
    }

    pub fn new(e: &Event, bg: Option<Estimate>) -> Self {
        let planes = e.planes;
        let directions = bg.and_then(|b| {
            let direction = |a| {
                let t = AXES.map(|x| traction(b.tensor, x, a));
                let v = sub(t, scale(a, dot(t, a)));
                let m = norm(v);
                (m > 1e-10).then(|| scale(v, 1. / m))
            };
            Some([direction(planes[0])?, direction(planes[1])?])
        });
        let preference = bg.map_or(0., |b| {
            let [a, b] = b.favorability(e);
            if (a - b).abs() < 1e-10 {
                0.
            } else {
                (a - b).signum()
            }
        });
        Self {
            planes,
            directions,
            preference,
        }
    }

    pub fn aligned(&self) -> bool {
        self.directions.is_some()
    }

    fn resolve(&self, s: Tensor, rule: Projection) -> f64 {
        let r = Resolved::new(s, self.planes);
        match (rule, self.directions) {
            (Projection::Aligned, Some([v, w])) => {
                let [a, b] = self.planes;
                let shear = (traction(s, a, v) + traction(s, b, w)) * 0.5;
                r.coupled() + (shear - r.shear)
            }
            (Projection::Preferred, _) => r.coupled() + self.preference * r.offset,
            _ => r.coupled(),
        }
    }

    /// Mechanical terms only, in Pa. Apply the local slab correction
    /// before resolving either plane or evaluating the isotropic tension.
    pub(crate) fn solid_waves(
        &self,
        host: &Transfer,
        slab: Option<Inclusion>,
        ratio: f64,
    ) -> [Waves; 3] {
        let [a, b] = self.planes;
        let project = |s| {
            let u = slab.map_or(s, |f| bonded(s, f.normal, f.nu, ratio));
            [
                traction(u, a, b),
                (traction(u, a, a) + traction(u, b, b)) * 0.5,
                (u[0] + u[1] + u[2]) / 3.,
            ]
        };
        let mut out = [Waves::default(); 3];
        for (i, s) in host.stress.iter().enumerate() {
            let re = project(s.map(|z| z.re));
            let im = project(s.map(|z| z.im));
            for k in 0..3 {
                out[k][i] = 1000. * C::new(re[k], im[k]);
            }
        }
        out
    }

    /// Split the catalog solution before applying a changing friction law.
    /// The input includes friction-weighted undrained and D=1 terms. Remove
    /// that factor to obtain the effective unclamping amplitude in Pa.
    pub fn state_waves(&self, host: &Transfer, slab: Option<Inclusion>, ratio: f64) -> [Waves; 3] {
        let mut out = [Waves::default(); 3];
        for (i, stress) in host.stress.iter().enumerate() {
            let (shear, coupled) = if let Some(f) = slab {
                let project = |s| Resolved::new(bonded(s, f.normal, f.nu, ratio), self.planes);
                let re = project(stress.map(|v| v.re));
                let im = project(stress.map(|v| v.im));
                (
                    C::new(re.shear, im.shear),
                    C::new(re.coupled(), im.coupled()),
                )
            } else {
                (host.shear[i], host.layered[i])
            };
            // Third wave is the solid mean tension, without ocean
            // pore pressure. It perturbs the mineral phase boundary.
            let mean = |s| {
                let v = slab.map_or(s, |f| bonded(s, f.normal, f.nu, ratio));
                (v[0] + v[1] + v[2]) / 3.
            };
            out[2][i] = 1000. * C::new(mean(stress.map(|x| x.re)), mean(stress.map(|x| x.im)));
            out[0][i] = 1000. * shear;
            out[1][i] = 1000. * (coupled - shear + host.extra[1][i]) / FRICTION;
        }
        out
    }

    pub fn waves(
        &self,
        host: &Transfer,
        slab: Option<Inclusion>,
        ratio: f64,
        rule: Projection,
    ) -> Waves {
        let project = |s| {
            let adjusted = slab.map_or(s, |f| bonded(s, f.normal, f.nu, ratio));
            self.resolve(adjusted, rule)
        };
        std::array::from_fn(|i| {
            let w = host.stress[i];
            // Resolved includes the new undrained trace. Add the original
            // friction-weighted D=1 boundary correction exactly once.
            C::new(project(w.map(|v| v.re)), project(w.map(|v| v.im))) + host.extra[1][i]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coupled::B;
    use crate::tests::example;

    fn close(x: f64, y: f64) {
        assert!((x - y).abs() < 1e-11, "{x} != {y}");
    }

    #[test]
    fn dipping_plane_preserves_traction_and_tangent_strain() {
        let s = [-3., 0.1, 2., 4., -1., 0.5];
        let n = [0.6, 0.64, -0.48];
        let tangents = [[0., 0.6, 0.8], [0.8, -0.48, 0.36]];
        let nu = 0.28;
        let r = 1.2;
        let adjusted = bonded(s, n, nu, r);
        assert_eq!(bonded(s, n, nu, 1.), s);
        assert_eq!(adjusted, bonded(s, scale(n, -1.), nu, r));
        for (v, x) in bonded(adjusted, n, nu, 1. / r).into_iter().zip(s) {
            close(v, x);
        }
        for a in AXES {
            close(traction(adjusted, n, a), traction(s, n, a));
        }
        for a in tangents {
            close(dot(a, n), 0.);
            for b in tangents {
                let strain = |t: Tensor, g: f64| {
                    (traction(t, a, b) - nu / (1. + nu) * t[..3].iter().sum::<f64>() * dot(a, b))
                        / (2. * g)
                };
                close(strain(s, 1.), strain(adjusted, r));
            }
        }
        let flat = bonded(s, AXES[0], nu, r);
        close(flat[5], s[5] * r);
        close(flat[3], s[3]);
        close(flat[4], s[4]);
    }

    #[test]
    fn signed_distance_uses_sea_level_but_rock_layer_uses_solid_depth() {
        let mut frame = Frame {
            id: "test".into(),
            depth_km: 20.,
            normal: [0.5, 0., 3f64.sqrt() / 2.],
            rms_km: 0.,
            overlap: false,
        };
        let layers = [
            Layer {
                thickness_km: 15.,
                nu: 0.3,
                shear_gpa: 10.,
            },
            Layer {
                thickness_km: f64::INFINITY,
                nu: 0.2,
                shear_gpa: 40.,
            },
        ];
        let at = |z| Inclusion::new(Some(&frame), &layers, z, -5.).unwrap();
        assert!(!at(14.99).inside(50.));
        assert_eq!(at(15.).nu, 0.2);
        assert!(at(15.).inside(50.));
        assert!(at(114.99).flat().inside(50.));
        assert!(!at(115.).inside(50.));
        frame.overlap = true;
        assert!(Inclusion::new(Some(&frame), &layers, 15., -5.).is_none());
        assert!(Inclusion::new(None, &layers, 15., -5.).is_none());
    }

    #[test]
    fn slab_intersections_split_the_halfspace_and_preserve_the_unit_contrast() {
        use crate::layers;
        let frame = Frame {
            id: "test".into(),
            depth_km: 20.,
            normal: [0.5, 0., 3f64.sqrt() / 2.],
            rms_km: 0.,
            overlap: false,
        };
        let layers = [
            Layer {
                thickness_km: 30.,
                nu: 0.3,
                shear_gpa: 10.,
            },
            Layer {
                thickness_km: f64::INFINITY,
                nu: 0.2,
                shear_gpa: 40.,
            },
        ];
        let stack = insert_layer(&layers, &frame, -5., 50., 1.1);
        assert_eq!(stack.len(), 4);
        for (l, (h, g)) in
            stack
                .iter()
                .zip([(15., 10.), (15., 11.), (85., 44.), (f64::INFINITY, 40.)])
        {
            assert_eq!(l.thickness_km, h);
            close(l.shear_gpa, g);
        }
        let unit = insert_layer(&layers, &frame, -5., 50., 1.);
        for z in [5., 15., 30., 100., 115., 150.] {
            let a = layers::solve(&layers, 0.02, z);
            let b = layers::solve(&unit, 0.02, z);
            close(a.stress.zz, b.stress.zz);
            close(a.stress.xx, b.stress.xx);
            close(a.stress.yy, b.stress.yy);
            close(a.stress.phi_prime, b.stress.phi_prime);
            close(a.surface_pressure, b.surface_pressure);
            for j in [0, 2] {
                close(b.jumps()[j].value, 0.);
                close(b.jumps()[j].derivative, 0.);
            }
        }
        // A coincident interface must not introduce zero thickness.
        let aligned = insert_layer(&layers, &frame, 10., 50., 1.1);
        assert_eq!(aligned.len(), 3);
        assert!(aligned.iter().all(|l| l.thickness_km > 0.));
    }

    fn estimate(tensor: Tensor) -> Option<Estimate> {
        Some(Estimate {
            tensor,
            events: 10,
            years: 6,
            coherence: 1.,
        })
    }

    #[test]
    fn aligned_shear_is_a_directional_derivative() {
        let e = example(0., 0.);
        let s = [-1., 0.1, 3., 2., 0.25, 0.5];
        let bg = [0., 1., -1., -0.5, 0.5, 0.3];
        let f = Fault::new(&e, estimate(bg));
        let value = |h: f64| {
            let total = std::array::from_fn(|i| bg[i] + h * s[i]);
            let shear = e.planes.map(|a| {
                let t = AXES.map(|x| traction(total, x, a));
                norm(sub(t, scale(a, dot(t, a))))
            });
            let r = Resolved::new(total, e.planes);
            (shear[0] + shear[1]) * 0.5 + r.coupled() - r.shear
        };
        let derivative = (value(1e-5) - value(-1e-5)) / 2e-5;
        assert!((derivative - f.resolve(s, Projection::Aligned)).abs() < 1e-8);
        let mut scaled = bg.map(|x| x * 42.);
        for v in &mut scaled[..3] {
            *v -= 10.;
        }
        close(
            f.resolve(s, Projection::Aligned),
            Fault::new(&e, estimate(scaled)).resolve(s, Projection::Aligned),
        );
        let r = Resolved::new(s, e.planes);
        close(f.resolve(s, Projection::Preferred), r.coupled() + r.offset);
        for missing in [None, estimate([0.; 6])] {
            let fault = Fault::new(&e, missing);
            assert!(!fault.aligned());
            close(fault.resolve(s, Projection::Aligned), r.coupled());
            close(fault.resolve(s, Projection::Preferred), r.coupled());
        }
    }

    #[test]
    fn state_splits_catalog_waves_in_pa_with_and_without_a_slab() {
        let f = Fault::new(&example(0., 0.), None);
        let mut host = Transfer::default();
        let normal = C::new(-2., 0.75);
        let slip = C::new(0.3, -1.5);
        let pore = C::new(0.7, 0.1);
        host.stress[1][0] = normal;
        host.stress[1][3] = slip;
        host.shear[1] = slip;
        host.layered[1] = slip + FRICTION * normal * (0.5 - B / 3.);
        host.extra[1][1] = FRICTION * pore;
        let body = Inclusion {
            normal: AXES[0],
            nu: 0.25,
            inward: 1.,
        };
        for slab in [None, Some(body)] {
            let [shear, unclamp, mean] = f.state_waves(&host, slab, 1.15);
            let transverse = if slab.is_some() { -0.15 / 3. } else { 0. };
            let [solid_shear, solid_normal, solid_mean] = f.solid_waves(&host, slab, 1.15);
            assert_eq!(solid_shear, shear);
            assert_eq!(solid_mean, mean);
            assert!((solid_normal[1] - 500. * normal * (1. + transverse)).norm() < 1e-10);
            assert!((solid_normal[1] - B * mean[1] + 1000. * pore - unclamp[1]).norm() < 1e-10);
            let effective = 0.5 * (1. + transverse) - B * (1. + 2. * transverse) / 3.;
            assert!((mean[1] - 1000. * normal * (1. + 2. * transverse) / 3.).norm() < 1e-10);
            assert!((shear[1] - 1000. * slip).norm() < 1e-10);
            assert!((unclamp[1] - 1000. * (normal * effective + pore)).norm() < 1e-10);
            let original = f.waves(&host, slab, 1.15, Projection::Catalog);
            for (i, cfs) in original.into_iter().enumerate() {
                assert!((shear[i] + FRICTION * unclamp[i] - 1000. * cfs).norm() < 1e-10);
            }
        }
    }

    #[test]
    fn pressure_uses_new_trace_and_host_diffusion_once_in_both_quadratures() {
        let f = Fault::new(&example(0., 0.), None);
        let mut host = Transfer::default();
        let x = C::new(1., -2.);
        host.stress[2][0] = x;
        host.extra[1][2] = C::new(2., 1.);
        let slab = Inclusion {
            normal: AXES[0],
            nu: 0.25,
            inward: 1.,
        };
        let w = f.waves(&host, Some(slab), 1.15, Projection::Catalog);
        let transverse = -0.15 / 3.;
        let expected = FRICTION * ((1. + transverse) * 0.5 - B * (1. + 2. * transverse) / 3.);
        assert!((w[2] - x * expected - host.extra[1][2]).norm() < 1e-12);
        assert_eq!(w[0], C::default());
    }
}
