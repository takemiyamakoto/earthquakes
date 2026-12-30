// A separate test appended to a private copy of inputs.rs after locking.
// Leave all fitted and scored modules intact. No scores are calculated.
#[test]
fn erase_future_and_compare_forecasts() -> Result<()> {
    use crate::{census, evaluate, fit, forcing, metrics, pack, rolling};
    use serde_json::json;
    use std::fs;
    let start = year(2014);
    let grid = Grid::new(320);
    let full = Record::new(&grid)?;
    let mut events = data::full()?;
    events.extend(data::read(crate::trial::SMALL)?);
    events.retain(|e| e.time < start);
    events.sort_by(|a, b| a.time.total_cmp(&b.time));
    let truncated = Record::make(&grid, &events);
    let receivers = forcing::receivers()?;
    let sites = forcing::sites(&grid, &receivers, start)?;
    let (past, erased) = forcing::audit_prefix(receivers, start);
    assert!(erased > 0);
    let early = forcing::sites(&grid, &past, start)?;
    let mut cases = Vec::new();
    for h in [1, 7, 30] {
        let q = evaluate::cluster(h, 2014)?;
        let ledger: Vec<pack::Day> = serde_json::from_slice(&fs::read(pack::ledger(h, 2014))?)?;
        let raw = census::load(h, 2014, 0)?.swap_remove(0);
        for delay in [false, true] {
            let a = full.issue(start, h as f64, delay);
            let b = truncated.issue(start, h as f64, delay);
            let actual = full.outcomes(&a).iter().map(|y| *y as usize).sum::<usize>();
            assert!(truncated.outcomes(&b).iter().all(|y| *y == 0));
            assert_eq!(actual, ledger[0].n);
            assert_eq!(a.active, b.active);
            assert_eq!(a.recent, b.recent);
            let build = |s: &[Site], u: &Issue, record: &Record| {
                let labels = record.outcomes(u);
                u.recent
                    .iter()
                    .map(|&i| {
                        let mu = raw[i][4] as f64 * ledger[0].level[1];
                        let next = raw[i][3] as f64 * ledger[0].level[0];
                        Row {
                            x: u.features(s[i], i, mu, next),
                            mu,
                            y: labels[i],
                            day: start as u16,
                            cell: i as u32,
                        }
                    })
                    .collect::<Vec<_>>()
            };
            let x = build(&sites, &a, &full);
            let y = build(&early, &b, &truncated);
            assert!(!x.is_empty());
            for (first, second) in x.iter().zip(&y) {
                assert_eq!(first.x, second.x);
            }
            // The two tables intentionally have different outcome columns.
            let mut changed_by_model = 0;
            for &variant in fit::SPECS {
                let model = rolling::fitted(h, 2014, variant);
                let original = rolling::predict(&model, &x);
                let erased = rolling::predict(&model, &y);
                for ((before, after), row) in original.iter().zip(&erased).zip(&x) {
                    let l = row.mu * before.exp();
                    let r = row.mu * after.exp();
                    assert_eq!(l.to_bits(), r.to_bits());
                    assert_eq!(
                        metrics::probability(l, q).to_bits(),
                        metrics::probability(r, q).to_bits()
                    );
                    changed_by_model += usize::from(l != row.mu);
                }
            }
            assert!(changed_by_model > 0);
            cases.push(json!({"days":h, "delayed":delay,"removedLabels":actual,
                   "eligible":x.len(),"forecastsChecked":x.len()*fit::SPECS.len(),
                   "nontrivial":changed_by_model,"differences":0}));
        }
    }
    assert!(cases
        .iter()
        .any(|v| v["removedLabels"].as_u64().unwrap() > 0));
    pack::write_file(
        &pack::result("future-check.json"),
        &json!({
            "issue":"2014-01-01T00:00:00Z","removedReceivers":erased,
            "scope":"Correction and chance conversion at fixed prior baseline, ledger and rules",
            "cases":cases
        }),
    )?;
    Ok(())
}
