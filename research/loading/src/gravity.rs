//! Degree-two body tides on an isotropic elastic sphere. This is a surface
//! stress proxy. It omits ocean loading, pore pressure and variation with depth.
use crate::ephem::{of_date, Instant, Planet, AU};
use crate::tide::{self, Pull, Site, Strain};
use crate::Stress;

const SHEAR_KPA: f64 = 30e6; // 30 GPa
const POISSON: f64 = 0.25;

/// Zero radial traction at a free surface gives plane stress. Here tl is
/// tensor shear strain, so its stress is 2 G tl. Positive means tension.
fn plane_stress(e: Strain) -> Stress {
    let common = POISSON / (1. - POISSON) * e.areal();
    Stress {
        rr: 0.,
        ss: 2. * SHEAR_KPA * (e.tt + common),
        ee: 2. * SHEAR_KPA * (e.ll + common),
        se: 2. * SHEAR_KPA * e.tl,
    }
}

fn planet_pull(p: Planet, t: f64, i: &Instant) -> Pull {
    let [lon, lat, au] = of_date(p.geocentric(t), t);
    // Ecliptic of date to the equator, then into the rotating Earth frame.
    let (sl, cl) = lon.to_radians().sin_cos();
    let (sb, cb) = lat.to_radians().sin_cos();
    let (se, ce) = i.obliquity.to_radians().sin_cos();
    let (x, y, z) = (cb * cl, ce * cb * sl - se * sb, se * cb * sl + ce * sb);
    let (s, c) = i.sidereal.to_radians().sin_cos();
    Pull {
        size: tide::size(tide::GM_SUN * p.mass(), au * AU * 1e3),
        toward: [c * x + s * y, c * y - s * x, z],
    }
}

/// Stress in kPa from the Moon, the Sun and the other planets together,
/// at UTC time t in days since 1970. Each planet acts along its own axis.
pub fn gravity(site: &Site, t: f64) -> [Stress; 3] {
    use Planet::*;
    let i = Instant::at(t);
    let [moon, sun] = tide::pulls(&i);
    let planets =
        [Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune].map(|p| planet_pull(p, t, &i));
    let load = |pulls: &[Pull]| plane_stress(tide::strain(site, pulls));
    [load(&[moon]), load(&[sun]), load(&planets)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::parse;
    use curved_patches::dot;

    #[test]
    fn one_microstrain_in_south_gives_kpa_and_signed_shear() {
        let s = plane_stress(Strain {
            tt: 1e-6,
            ll: 0.,
            tl: -0.5e-6,
        });
        assert_eq!(s.rr, 0.);
        assert!((s.ss - 80.).abs() < 1e-12);
        assert!((s.ee - 20.).abs() < 1e-12);
        assert!((s.se + 30.).abs() < 1e-12);
    }

    #[test]
    fn mean_moon_stretches_both_bulges_and_compresses_in_between() {
        let moon = Pull {
            size: tide::size(tide::GM_MOON, 3.844e8),
            toward: [1., 0., 0.],
        };
        let at = |lon| plane_stress(tide::strain(&Site::new(0., lon), &[moon]));
        for lon in [0., 180., -180.] {
            let s = at(lon);
            assert!((s.ss - 1.981).abs() < 0.001);
            assert!((s.ss - s.ee).abs() < 1e-12 && s.se.abs() < 1e-12);
        }
        let side = at(90.);
        assert!(side.ss < side.ee && side.ee < 0.);
    }

    #[test]
    fn venus_points_at_the_sun_during_transit() {
        let t = parse("2012-06-06T01:30").unwrap();
        let i = Instant::at(t);
        let venus = planet_pull(Planet::Venus, t, &i);
        let sun = tide::pulls(&i)[1];
        assert!(dot(venus.toward, sun.toward) > 0.3_f64.to_radians().cos());
        let ratio = venus.size / sun.size;
        assert!((8e-5..1.3e-4).contains(&ratio));
    }

    #[test]
    fn three_loads_keep_their_scale_and_orientation_across_the_dateline() {
        let t = parse("2004-06-08T08:20").unwrap();
        let a = gravity(&Site::new(30., -180.), t);
        let b = gravity(&Site::new(30., 180.), t);
        for (x, y) in a.iter().zip(b) {
            assert!((x.ss - y.ss).abs() < 1e-12);
            assert!((x.ee - y.ee).abs() < 1e-12);
            assert!((x.se - y.se).abs() < 1e-12);
        }
        let [moon, sun, planets] = a.map(|s| s.ss.hypot(s.ee).hypot(s.se));
        assert!((0.1..5.).contains(&moon));
        assert!((0.1..2.).contains(&sun));
        assert!((1e-6..2e-4).contains(&planets));
    }
}
