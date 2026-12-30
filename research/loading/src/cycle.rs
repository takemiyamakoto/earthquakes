//! Export only to the local analysis pipeline. The repository stores
//! aggregate summaries, not the event table or the 127-site time tracks.
use crate::recurrence::{self, History};
use crate::stats::mean;
use crate::{dates, ocean, regime, subduction, Error};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{self, Write};
use std::path::Path;

fn history(h: History) -> Value {
    json!({"matches":h.matches,"episodes":h.episodes,"age_days":h.age_days,
        "log_age":h.log_age,"elapsed":h.elapsed,"large_age_days":h.large_age_days})
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let events = ocean::history(root, archive)?;
    let model = subduction::Model::read(root, &events)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut digest = Sha256::new();
    let mut count = 0;
    let mut status = Ok(());
    let first = dates::civil(1976, 1, 1) as f64;
    subduction::for_each(
        &events,
        &|e, y| {
            let complete = y >= 1986;
            let r = if complete {
                regime::at(e, &events)
            } else {
                None
            };
            let cutoff = dates::civil(y, 1, 1) as f64;
            let prior = complete.then(|| history(recurrence::at(e, &events, cutoff)));
            let recent = (recurrence::start(e.time - 7.) >= first)
                .then(|| history(recurrence::at(e, &events, e.time - 7.)));
            let [catalog, previous, aligned] = model.history_tracks(e, y, r.map(|v| v.estimate));
            let mut track = catalog;
            let center = mean(&track);
            for x in &mut track {
                *x -= center;
            }
            let state = r.map(|v| {
                json!({"class":v.class,"vertical":v.vertical,"alignment":v.alignment,
            "variability":v.variability,"coherence":v.estimate.coherence,
            "years":v.estimate.years,"neighbors":v.estimate.events})
            });
            json!({"year":y,"lat":e.lat,"lon":e.lon,"depth":e.depth,"mw":e.mw,
               "free":e.free_depth,"fault":ocean::fault_class(e),"regime":state,
               "history":prior,"recent":recent,"previous":previous[0]-mean(&previous),
               "aligned":complete.then(||aligned[0]-mean(&aligned)), "track":track.as_slice()})
        },
        |_, _, row| {
            if status.is_ok() {
                let mut line = row.to_string();
                line.push('\n');
                digest.update(line.as_bytes());
                status = out.write_all(line.as_bytes());
                count += 1;
            }
        },
    );
    status?;
    let footer = json!({"count":count,"sha256":format!("{:x}",digest.finalize()),
        "plan_sha256":format!("{:x}",Sha256::digest(include_bytes!("../cycle-plan.md")))});
    writeln!(out, "{footer}")?;
    out.flush()?;
    Ok(())
}
