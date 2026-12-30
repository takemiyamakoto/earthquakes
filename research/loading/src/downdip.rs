//! Worldwide comparison panel. Only the ignored cache receives individual
//! centroid data, slab tangents, harmonic coefficients and UTC clocks.
use crate::coupled::{shift, FRICTION, STEPS};
use crate::elastic::phases;
use crate::hankel::Waves;
use crate::opposition::quiet_above;
use crate::slab::{Frame, Slabs};
use crate::{dates, ocean, quiet, seven, subduction::Model, Error, Event};
use serde_json::{json, Value};
use std::{io::Write, path::Path, thread};

pub(crate) fn eligible(e: &Event, earlier: &[Event]) -> bool {
    e.time >= dates::civil(1990, 1, 8) as f64
        && e.time < dates::civil(2026, 1, 1) as f64
        && e.mw >= 5.
        && e.depth > 70.
        && e.depth <= 150.
        && quiet(e, earlier)
}

fn row(
    e: &Event,
    earlier: &[Event],
    slab: Option<&Frame>,
    [shear, unclamp, _]: [Waves; 3],
) -> Value {
    let year = dates::date(e.time.floor() as i64).0;
    let mut target = seven::geometry(e, slab);
    let pair = |w: Waves| [[w[0].re, w[0].im], [w[1].re, w[1].im]];
    let response = std::array::from_fn(|j| shear[j] + FRICTION * unclamp[j]);
    // Preserve zero responses and uncovered frames so the analysis can
    // report exactly where phase or down-dip angles are undefined.
    let times: Vec<_> = (0..STEPS)
        .map(|j| {
            let [m, s, _, _] = phases(shift(e.time, year, j));
            [m.re, m.im, s.re, s.im]
        })
        .collect();
    target["year"] = json!(year);
    target["lat"] = json!(e.lat);
    target["lon"] = json!(e.lon);
    target["mw"] = json!(e.mw);
    target["depth"] = json!(e.depth);
    target["free"] = target["free_depth"].take();
    target.as_object_mut().unwrap().remove("free_depth");
    target["quiet"] = json!(true);
    target["quiet5"] = json!(quiet_above(e, earlier, 5.));
    target["shear"] = json!(pair(shear));
    target["unclamp"] = json!(pair(unclamp));
    target["response"] = json!(pair(response));
    target["times"] = json!(times);
    target
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let events = ocean::history(root, archive)?;
    let slabs = Slabs::read(root)?;
    let model = Model::read(root, &events)?;
    let ids: Vec<_> = (0..events.len())
        .filter(|&i| eligible(&events[i], &events[..i]))
        .collect();
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    out.write_all(br#"{"targets":["#)?;
    // Run the ocean integrals in parallel in bounded batches and stream
    // the larger clocks in catalog order, independent of worker count.
    let compute = |&i: &usize| model.state_waves(&events[i]);
    let mut first = true;
    for batch in ids.chunks(512) {
        let waves = thread::scope(|scope| {
            let jobs: Vec<_> = batch
                .chunks(batch.len().div_ceil(workers))
                .map(|chunk| scope.spawn(move || chunk.iter().map(compute).collect::<Vec<_>>()))
                .collect();
            jobs.into_iter()
                .flat_map(|job| job.join().unwrap())
                .collect::<Vec<_>>()
        });
        for (&i, w) in batch.iter().zip(waves) {
            let e = &events[i];
            let slab = slabs.at(e.lat, e.lon);
            let record = row(e, &events[..i], slab.as_ref(), w);
            if !first {
                out.write_all(b",")?;
            }
            first = false;
            serde_json::to_writer(&mut out, &record)?;
        }
    }
    out.write_all(b"]}")?;
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    #[test]
    fn exact_time_depth_magnitude_and_history_bounds() {
        let start = dates::civil(1990, 1, 8) as f64;
        let end = dates::civil(2026, 1, 1) as f64;
        let e = Event {
            depth: 150.,
            mw: 5.,
            ..example(start, 179.8)
        };
        assert!(eligible(&e, &[]));
        assert!(!eligible(
            &Event {
                time: start - 0.01,
                ..e
            },
            &[]
        ));
        assert!(eligible(
            &Event {
                time: end - 0.01,
                ..e
            },
            &[]
        ));
        assert!(!eligible(&Event { time: end, ..e }, &[]));
        assert!(!eligible(&Event { depth: 70., ..e }, &[]));
        assert!(!eligible(&Event { depth: 150.1, ..e }, &[]));
        assert!(!eligible(&Event { mw: 4.999, ..e }, &[]));
        // A shallow parent across the antimeridian is still in scope,
        // even if earlier than the first allowed receiver.
        assert!(!eligible(&e, &[example(start - 7., -179.8)]));
        assert!(eligible(&e, &[example(start - 7.001, -179.8)]));
        let other = Event {
            mw: 5.,
            ..example(start - 1., -179.8)
        };
        assert!(eligible(&e, &[other]));
        let target = row(&e, &[other], None, [Waves::default(); 3]);
        assert_eq!(target["quiet5"], false);
        assert_eq!(target["quiet"], true);
    }

    #[test]
    fn clock_columns_signed_pa_zero_amplitude_and_overlap() {
        let e = Event {
            depth: 78.,
            ..example(dates::civil(2016, 2, 29) as f64 + 0.5, 129.)
        };
        let frame = Frame {
            id: "test".into(),
            depth_km: 90.,
            normal: [1., 0., 0.],
            rms_km: 1.,
            overlap: true,
        };
        let mut w = [Waves::default(); 3];
        w[0][0] = num_complex::Complex64::new(2., -50.);
        w[1][0] = num_complex::Complex64::new(-10., 5.);
        let target = row(&e, &[], Some(&frame), w);
        assert_eq!(target["overlap"], true);
        assert!(target["slab"].is_null());
        assert_eq!(target["response"], json!([[-4., -47.], [0., 0.]]));
        assert_eq!(target["shear"][0], json!([2., -50.]));
        assert_eq!(target["unclamp"][0], json!([-10., 5.]));
        assert_eq!(target["times"].as_array().unwrap().len(), STEPS);
        for j in [0, STEPS - 1] {
            let [m, s, _, _] = phases(shift(e.time, 2016, j));
            assert_eq!(target["times"][j], json!([m.re, m.im, s.re, s.im]));
        }
    }
}
