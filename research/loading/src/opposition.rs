//! A local-only panel for spring–neap comparisons, including small and
//! clustered events. Prior events for the quiet flags come from the entire
//! archive, outside the depth bands, study years and eleven cells too.
use crate::coupled::{shift, FRICTION, STEPS};
use crate::elastic::phases;
use crate::{dates, distance, ocean, quiet, subduction::Model, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

pub(crate) fn center(lat: f64, lon: f64) -> [i32; 2] {
    let y = (lat + 0.5).floor() as i32;
    let x = (lon + 0.5).floor() as i32;
    [y, (x + 180).rem_euclid(360) - 180]
}

fn eligible(year: i64, depth: f64) -> bool {
    (1977..=2025).contains(&year) && depth > 0. && (depth <= 40. || (depth > 70. && depth <= 150.))
}

// Keep solar time fixed on every day of the centroid month. Offset
// zero comes first. Both local tractions are applied later in Python.
fn month(time: f64) -> Vec<[f64; 2]> {
    let day = time.floor() as i64;
    let (y, m, _) = dates::date(day);
    let begin = dates::civil(y, m, 1);
    let end = if m == 12 {
        dates::civil(y + 1, 1, 1)
    } else {
        dates::civil(y, m + 1, 1)
    };
    (0..end - begin)
        .map(|i| {
            let date = begin + (day - begin + i) % (end - begin);
            let z = phases(time + (date - day) as f64)[0];
            [z.re, z.im]
        })
        .collect()
}

pub(crate) fn quiet_above(event: &Event, earlier: &[Event], mw: f64) -> bool {
    !earlier
        .iter()
        .rev()
        .take_while(|p| event.time - p.time <= 7.)
        .any(|p| p.time < event.time && p.mw >= mw && distance(p, event) <= 200.)
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let previous = std::fs::read(root.join("research/loading/beats-results.json"))?;
    let beats: Value = serde_json::from_slice(&previous)?;
    let centers = beats["cells"]
        .as_array()
        .ok_or("no cell list")?
        .iter()
        .map(|row| serde_json::from_value::<[i32; 2]>(row["center"].clone()))
        .collect::<Result<Vec<_>, _>>()?;
    if centers.len() != 11
        || centers
            .iter()
            .enumerate()
            .any(|(i, c)| centers[..i].contains(c))
    {
        return Err("expected eleven distinct cells".into());
    }
    let events = ocean::history(root, archive)?;
    let model = Model::read(root, &events)?;
    let mut targets = Vec::new();
    for (i, e) in events.iter().enumerate() {
        let year = dates::date(e.time.floor() as i64).0;
        if !eligible(year, e.depth) {
            continue;
        }
        let Some(cell) = centers.iter().position(|&c| c == center(e.lat, e.lon)) else {
            continue;
        };
        let [shear, normal, _] = model.state_waves(e);
        // Unlike the older dot-product export, keep the signed imaginary
        // part so each ocean stress is Re(response * time phasor).
        let response = std::array::from_fn::<_, 4, _>(|i| {
            let z = shear[i] + FRICTION * normal[i];
            [z.re, z.im]
        });
        if response
            .iter()
            .any(|[a, b]| !a.hypot(*b).is_finite() || (*a == 0. && *b == 0.))
        {
            return Err(format!("undefined tidal phase at catalog index {i}").into());
        }
        let times: Vec<Vec<_>> = (0..STEPS)
            .map(|j| {
                phases(shift(e.time, year, j))
                    .into_iter()
                    .flat_map(|v| [v.re, v.im])
                    .collect()
            })
            .collect();
        let earlier = &events[..i];
        targets.push(json!({"time":e.time,"year":year,"lat":e.lat,"lon":e.lon,
            "depth":e.depth,"mw":e.mw,"free":e.free_depth,"fault":ocean::fault_class(e),
            "cell":cell,"quiet":quiet(e,earlier),"quiet5":quiet_above(e,earlier,5.),
            "quiet_any":quiet_above(e,earlier,f64::NEG_INFINITY),
            "response":response,"times":times,"month":month(e.time)}));
    }
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"beats_sha256":format!("{:x}",Sha256::digest(previous)), "targets":targets}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    #[test]
    fn clock_cycles_across_month_end_including_leap_day() {
        for (y, m, n) in [(2000, 2, 29), (2001, 2, 28), (2025, 12, 31)] {
            let t = dates::civil(y, m, n) as f64 + 0.25;
            let days = month(t);
            assert_eq!(days.len(), n as usize);
            for (i, offset) in [(0, 0), (1, 1 - n), (n - 1, -1)] {
                let z = phases(t + offset as f64);
                assert_eq!(days[i as usize], [z[0].re, z[0].im]);
                assert_eq!(z[1], phases(t)[1]);
            }
        }
    }

    #[test]
    fn original_cell_edges_across_dateline() {
        assert_eq!(center(-30.5, 181.5), [-30, -178]);
        assert_eq!(center(-29.5, -177.5), [-29, -177]);
        assert_eq!(center(0., 179.5), [0, -180]);
        assert_eq!(center(-0.5, -180.5), [0, -180]);
    }

    #[test]
    fn depth_and_year_cutoffs() {
        assert!(eligible(1977, 40.));
        assert!(eligible(2025, 150.));
        for z in [0., 40.1, 70., 150.1] {
            assert!(!eligible(2000, z));
        }
        for year in [1976, 2026] {
            assert!(!eligible(year, 20.));
        }
    }

    #[test]
    fn lookback_uses_strictly_earlier_events_and_inclusive_limits() {
        let e = example(8., 179.5);
        let mut p = example(1., -179.5);
        assert_eq!(quiet(&e, &[p]), quiet_above(&e, &[p], 5.5));
        p.mw = 5.;
        assert!(quiet(&e, &[p]));
        assert!(!quiet_above(&e, &[p], 5.));
        p.mw = 4.99;
        assert!(quiet_above(&e, &[p], 5.));
        assert!(!quiet_above(&e, &[p], f64::NEG_INFINITY));
        p.time = 8.;
        assert!(quiet_above(&e, &[p], f64::NEG_INFINITY));
        p.time = 0.999;
        assert!(quiet_above(&e, &[p], f64::NEG_INFINITY));
    }
}
