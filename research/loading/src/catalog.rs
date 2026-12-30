//! Global CMT, distributed as five fixed-width lines per event. The original
//! studies read 1999–2013. Only the ocean comparison reads the longer series.
use crate::{dates, tide::Site, Stress};
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// Centroid time, in UTC days since 1970-01-01.
    pub time: f64,
    /// Centroid coordinates in degrees north and east, depth in km down.
    pub lat: f64,
    pub lon: f64,
    pub depth: f64,
    pub free_depth: bool,
    pub mw: f64,
    pub site: Site,
    pub shear: Stress,
    /// Catalog T, B and P plunges in degrees, independent of plane choice.
    pub plunges: [f64; 3],
    /// Unit normals of the two nodal planes, shallower dip first.
    pub planes: [[f64; 3]; 2],
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// GCMT reports plunge down from the horizontal and azimuth clockwise from
/// north. Keep the rounded axes as published, in the local up, south, east basis.
fn axis(plunge: f64, azimuth: f64) -> [f64; 3] {
    let (sp, cp) = plunge.to_radians().sin_cos();
    let (sa, ca) = azimuth.to_radians().sin_cos();
    [-sp, -cp * ca, cp * sa]
}

/// The double-couple shear has the same sign on either nodal plane. The
/// off-diagonal component is a tensor entry, counted twice in a contraction.
fn projection(t: [f64; 3], p: [f64; 3]) -> Stress {
    let entry = |i: usize, j: usize| (t[i] * t[j] - p[i] * p[j]) / 2.;
    Stress {
        rr: entry(0, 0),
        ss: entry(1, 1),
        ee: entry(2, 2),
        se: entry(1, 2),
    }
}

fn planes(t: [f64; 3], p: [f64; 3]) -> [[f64; 3]; 2] {
    let mut n = [1., -1.].map(|sign| {
        let v = std::array::from_fn(|i| t[i] + sign * p[i]);
        curved_patches::scale(v, 1. / curved_patches::norm(v))
    });
    if n[0][0].abs() < n[1][0].abs() {
        n.swap(0, 1);
    }
    n
}

fn decode(origin: &str, centroid: &str, tensor: &str, axes: &str) -> Option<Event> {
    let day = origin.get(5..15)?.replace('/', "-");
    // The NDK occasionally rounds seconds to 60.0. dates::parse carries
    // them into the next minute. The centroid offset can have either sign.
    let time = dates::parse(&format!("{day}T{}", origin.get(16..26)?))?;
    let number = |line: &str, start, end| {
        line.get(start..end)?
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
    };
    let time = time + number(centroid, 10, 18)? / 86_400.;
    let lat = number(centroid, 22, 29)?;
    let lon = number(centroid, 34, 42)?;
    let depth = number(centroid, 48, 53)?;
    let free_depth = match centroid.get(59..63)? {
        "FREE" => true,
        "FIX " | "BDY " => false,
        _ => return None,
    };
    // Line four gives the common exponent in dyne cm. Line five gives
    // the scalar moment's mantissa. One dyne cm is 10^-7 N m.
    let exponent = tensor.get(..2)?.trim().parse::<i32>().ok()?;
    let scalar = number(axes, 48, 56)?;
    if lat.abs() > 90. || lon.abs() > 180. || depth < 0. || scalar <= 0. {
        return None;
    }
    let mw = (2. / 3.) * (scalar.log10() + f64::from(exponent) - 7. - 9.1);
    let direction = |i: usize| {
        let plunge = number(axes, i, i + 3)?;
        let azimuth = number(axes, i + 3, i + 7)?;
        ((0. ..=90.).contains(&plunge) && (0. ..=360.).contains(&azimuth))
            .then(|| axis(plunge, azimuth))
    };
    let (t, p) = (direction(11)?, direction(41)?);
    let plunges = [
        number(axes, 11, 14)?,
        number(axes, 26, 29)?,
        number(axes, 41, 44)?,
    ];
    if curved_patches::dot(t, p).abs() > 0.05 || !(0. ..=90.).contains(&plunges[1]) {
        return None;
    }
    Some(Event {
        time,
        lat,
        lon,
        depth,
        free_depth,
        mw,
        site: Site::new(lat, lon),
        shear: projection(t, p),
        plunges,
        planes: planes(t, p),
    })
}

fn events(reader: impl BufRead) -> Result<Vec<Event>> {
    between(reader, 1999, 2014)
}

/// Read the two archives as one stream before cutting on centroid time.
pub fn ocean_history(archive: &[u8], later: &[u8]) -> Result<Vec<Event>> {
    between(std::io::Read::chain(archive, later), 1976, 2026)
}

fn between(reader: impl BufRead, start: i64, stop: i64) -> Result<Vec<Event>> {
    let years = dates::civil(start, 1, 1) as f64..dates::civil(stop, 1, 1) as f64;
    let first_day = format!("{start}/01/01");
    let end = format!("{stop}/01/01");
    let mut lines = reader.lines().enumerate();
    let mut out = vec![];
    while let Some((index, line)) = lines.next() {
        let origin = line?;
        let first = index + 1;
        let date = origin
            .get(5..15)
            .ok_or_else(|| format!("missing NDK date on line {first}"))?;
        if date >= end.as_str() {
            break;
        }
        let mut next = || -> Result<String> {
            let (_, line) = lines
                .next()
                .ok_or_else(|| format!("incomplete NDK record on line {first}"))?;
            Ok(line?)
        };
        next()?; // Source identifier, station counts and source function.
        let (centroid, tensor, axes) = (next()?, next()?, next()?);
        if date < first_day.as_str() {
            continue;
        }
        let event = decode(&origin, &centroid, &tensor, &axes)
            .ok_or_else(|| format!("invalid NDK record on line {first}"))?;
        if years.contains(&event.time) {
            out.push(event);
        }
    }
    out.sort_by(|a, b| a.time.total_cmp(&b.time));
    Ok(out)
}

pub fn read(path: &Path) -> Result<Vec<Event>> {
    events(BufReader::new(std::fs::File::open(path)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Synthetic NDK columns. T points northeast and P northwest.
    fn sample(when: &str, offset: f64) -> String {
        let centroid = format!(
            "CENTROID: {offset:8.1}    {:7.2}     {:8.2}      {:5.1}      FREE",
            -15., 170., 25.
        );
        let axes = format!(
            "V00{:8.3}{:3}{:4}{:8.3}{:3}{:4}{:8.3}{:3}{:4}{:8.3}",
            2., 0, 45, 0., 90, 0, -2., 0, 315, 2.
        );
        format!("TEST {when}\nsynthetic\n{centroid}\n25\n{axes}\n")
    }

    #[test]
    fn centroid_units_and_tensor_shear() {
        let row = sample("2005/06/30 23:59:60.0", -1.5);
        let e = events(row.as_bytes()).unwrap()[0];
        assert!((e.time - dates::parse("2005-06-30T23:59:58.5").unwrap()).abs() < 1e-10);
        assert_eq!((e.lat, e.lon, e.depth), (-15., 170., 25.));
        assert!(e.free_depth);
        assert_eq!(e.plunges, [0., 90., 0.]);
        assert!(!events(row.replace("FREE", "BDY ").as_bytes()).unwrap()[0].free_depth);
        assert_eq!(e.site.up, Site::new(-15., 170.).up);
        assert!((e.mw - (2e18_f64.log10() - 9.1) * 2. / 3.).abs() < 1e-12);
        let s = e.shear;
        assert!(s.rr.abs() + s.ss.abs() + s.ee.abs() < 1e-12);
        assert!((s.se + 0.5).abs() < 1e-12);
        assert!(curved_patches::dot(e.planes[0], e.planes[1]).abs() < 1e-12);
        assert!((curved_patches::norm(e.planes[0]) - 1.).abs() < 1e-12);
    }

    #[test]
    fn vertical_tension_and_horizontal_compression() {
        let s = projection(axis(90., 100.), axis(0., 360.));
        assert!((s.rr - 0.5).abs() < 1e-12);
        assert!((s.ss + 0.5).abs() < 1e-12);
        assert!(s.ee.abs() + s.se.abs() < 1e-12);
    }

    #[test]
    fn sort_and_cut_by_centroid_time() {
        let rows = [
            sample("1999/01/01 00:00:01.0", -2.),
            sample("1999/01/01 00:00:02.0", 4.),
            sample("1999/01/01 00:00:03.0", -3.),
            sample("2013/12/31 23:59:59.0", 1.),
            "TEST 2014/01/01".into(),
        ]
        .concat();
        let found = events(rows.as_bytes()).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].time, dates::parse("1999-01-01").unwrap());
        assert!((found[1].time - found[0].time - 6. / 86_400.).abs() < 1e-10);
    }

    #[test]
    fn ocean_reader_joins_before_centering_on_time_and_stops_after_2025() {
        let a = sample("2020/12/31 23:59:59.0", 2.);
        let b = [
            sample("2021/01/01 00:00:01.0", -2.),
            sample("2025/12/31 23:59:59.0", 1.),
            "TEST 2026/01/01".into(),
        ]
        .concat();
        let found = ocean_history(a.as_bytes(), b.as_bytes()).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found[0].time < dates::parse("2021-01-01").unwrap());
        assert!(found[1].time > dates::parse("2021-01-01").unwrap());
        assert!(events(a.as_bytes()).unwrap().is_empty());
    }

    #[test]
    fn reject_truncated_and_invalid_records() {
        assert!(events("TEST 2000/01/01 00:00:00.0\n".as_bytes()).is_err());
        let bad = sample("2000/01/01 00:00:00.0", f64::NAN);
        assert!(events(bad.as_bytes()).is_err());
    }
}
