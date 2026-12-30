//! M2 astronomical clocks only. Retain the receiver and target order from
//! the earlier comparison. Individual times and phases stay in the cache.
use crate::coupled::{shift, STEPS};
use crate::{catalog, dates, elastic::phases, state, verified, Error};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

const HOURS: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 8, 10, 12];

fn m2(time: f64) -> [f64; 2] {
    let z = phases(time)[0];
    [z.re, z.im]
}

// GCMT NDK line 1 gives the reference origin, line 3 the signed centroid
// offset in seconds. Reconstruct the exact centroid time as in catalog.rs.
// An ambiguous time alone cannot uniquely identify the origin.
fn origins(archive: &[u8], later: &[u8]) -> Result<BTreeMap<u64, (f64, f64)>, Error> {
    let mut map = BTreeMap::new();
    let mut lines = std::str::from_utf8(archive)?
        .lines()
        .chain(std::str::from_utf8(later)?.lines());
    while let Some(origin) = lines.next() {
        let mut next = || lines.next().ok_or("incomplete NDK record");
        next()?;
        let centroid = next()?;
        next()?;
        next()?;
        let day = origin
            .get(5..15)
            .ok_or("missing NDK day")?
            .replace('/', "-");
        let clock = origin.get(16..26).ok_or("missing NDK time")?;
        let time = dates::parse(&format!("{day}T{clock}")).ok_or("invalid origin time")?;
        let seconds: f64 = centroid
            .get(10..18)
            .ok_or("missing NDK offset")?
            .trim()
            .parse()?;
        let key = (time + seconds / 86400.).to_bits();
        map.entry(key)
            .and_modify(|v| *v = (f64::NAN, f64::NAN))
            .or_insert((time, seconds));
    }
    Ok(map)
}

fn clocks(time: f64, origin: f64, offset: f64) -> Value {
    let day = time.floor() as i64;
    let (year, month, date) = dates::date(day);
    let begin = dates::civil(year, month, 1);
    let end = if month == 12 {
        dates::civil(year + 1, 1, 1)
    } else {
        dates::civil(year, month + 1, 1)
    };
    let times: Vec<_> = (begin..end).map(|d| m2(time + (d - day) as f64)).collect();
    // Delays are positive when the stress precedes the event. Shift the
    // centroid first, then apply the same delay even across January 1.
    let lag = HOURS.map(|h| m2(time - f64::from(h) / 24.));
    let year_mean = HOURS.map(|h| {
        let mut mean = [0.; 2];
        for j in 0..STEPS {
            let phase = m2(shift(time, year, j) - f64::from(h) / 24.);
            for k in 0..2 {
                mean[k] += phase[k];
            }
        }
        mean.map(|v| v / STEPS as f64)
    });
    json!({"time":time, "month":times, "index":date-1, "lag":lag, "year_mean":year_mean,
           "origin":m2(origin), "centroid_minus_origin_s":offset})
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let (input, hash) = state::inputs(root)?;
    let book: Value = serde_json::from_slice(include_bytes!("../gcmt.json"))?;
    let later = verified(
        &root.join(".cache/loading/later.ndk"),
        &book["outputs"]["later.ndk"],
    )?;
    let events = catalog::ocean_history(archive, &later)?;
    let times = origins(archive, &later)?;
    let mut targets = Vec::new();
    for record in input["targets"].as_array().unwrap() {
        let (event, _) = state::receiver(&events, record);
        let &(origin, offset) = times
            .get(&event.time.to_bits())
            .ok_or("missing NDK origin")?;
        if !offset.is_finite() {
            return Err("ambiguous NDK origin".into());
        }
        targets.push(clocks(event.time, origin, offset));
    }
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"state_sha256":hash, "hours":HOURS, "targets":targets}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_keep_the_utc_clock_and_observed_day() {
        for (date, length, idx) in [
            ("2000-02-29", 29, 28),
            ("2001-02-01", 28, 0),
            ("1999-12-31", 31, 30),
        ] {
            let t = dates::parse(date).unwrap() + 0.25;
            let c = clocks(t, t, 0.);
            let days = c["month"].as_array().unwrap();
            assert_eq!(days.len(), length);
            assert_eq!(c["index"], idx);
            assert_eq!(days[idx], c["lag"][0]);
            assert_eq!(days[0], json!(m2(t - idx as f64)));
        }
    }

    #[test]
    fn lag_is_subtracted_after_shift_even_across_year_start() {
        let t = dates::parse("2001-01-01T01:00").unwrap();
        let c = clocks(t, t, 0.);
        assert_eq!(c["lag"][9], json!(m2(t - 0.5)));
        let average = (0..STEPS)
            .map(|i| m2(t + 365. * i as f64 / STEPS as f64 - 0.5)[0])
            .sum::<f64>()
            / STEPS as f64;
        assert!((average - c["year_mean"][9][0].as_f64().unwrap()).abs() < 1e-11);
    }

    #[test]
    fn signed_centroid_offset_preserves_origin() {
        let ndk = b"TEST 2001/02/03 00:00:00.0\nid\nCENTROID:     -2.0\ntensor\naxes\n";
        let time = dates::parse("2001-02-03").unwrap();
        let key = (time - 2. / 86400.).to_bits();
        assert_eq!(origins(ndk, b"").unwrap()[&key], (time, -2.));
        assert!(!origins(ndk, ndk).unwrap()[&key].1.is_finite());
        assert!(origins(b"TEST\n", b"").is_err());
    }
}
