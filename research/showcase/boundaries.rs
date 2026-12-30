// Read-only diagnostic for the exceptional 2006–07 month-control rows.
// Compare unrounded, freshly constructed attributes with archived attributes.
// Directly traverse the saved forest without the census memoization.
#[test]
fn monthly_boundaries() -> Result<()> {
    use serde_json::json;
    let (h, y, b) = (30, 2006, 7);
    let s = archive::spots(h).swap_remove(b);
    let expected = archive::expected(h, y, s.len());
    let raw = load(h, y, 0)?;
    let forests: Vec<Forests> = serde_json::from_slice(&fs::read(archive::basefile(h, y))?)?;
    let fits = PARTS.map(|name| archive::seen(name, h, y, s.len()));
    let factors = forests[0].factors(&fits[0].features, h as f64);
    let variants = PARTS.map(crate::mix::variant);
    let set = Setup::new(2026, false)?;
    let grid = &set.w.grid;
    let merged = trial::merged(&set, &variants[1]).unwrap();
    let maps = set.maps_for(&variants[1]);
    let ids: Vec<_> = (0..=b).collect();
    let blocks: Vec<_> = parallel::map(&ids, |&a| {
        Block::new(
            &merged,
            maps[a].clone(),
            crate::reference::Span::new(set.starts[a], set.ends[a], h as f64),
            variants[1].smallest,
            variants[1].read,
        )
    });
    let physics = Physics::new(&merged, &blocks, &variants[1], &fits[1].vector());
    let mut out = vec![];
    let tree_keys = forests.iter().map(Index::new).collect::<Vec<_>>();
    for (j, u) in s.iter().enumerate() {
        let c = u.cell;
        let i = ((u.issue - set.starts[b]) / h as f64).round() as usize;
        let saved = raw[i][c][4] as f64;
        let ratio = (saved / expected[j][1]).ln();
        let next = (factors[j] * fits[0].count[j] / expected[j][0]).ln();
        if next.abs() > 1e-5 {
            let mut close = vec![];
            let x = &fits[0].features[j];
            for (k, &v) in x.iter().enumerate() {
                for &cut in &tree_keys[0].0[k] {
                    if (v - cut).abs() <= 1e-12 {
                        let mut probes = vec![];
                        for test in [cut.next_down(), cut, cut.next_up()] {
                            let mut z = x.clone();
                            z[k] = test;
                            let factor = forests[0].factors(&[z], h as f64)[0];
                            probes.push((factor * fits[0].count[j] / expected[j][0]).ln());
                        }
                        close.push(
                            json!({"index":k,"value":v,"cut":cut,"leftAtRightLogRatios":probes}),
                        );
                    }
                }
            }
            out.push(json!({"model":"Next","utcDay":u.issue,"cell":c,"event":u.event.is_some(),"storedLogRatio":next,"nearSplits":close}));
        }
        if ratio.abs() <= 1e-5 {
            continue;
        }
        let mut parts = vec![];
        let mut sum = 0_f32;
        for p in [1, 2] {
            let m = physics.moment(&variants[p], u.issue);
            let v = learn::view(
                physics.book,
                &physics.t,
                &physics.k,
                physics.b,
                &physics.l,
                &m,
                true,
                c,
            );
            let pace = fits[p].pace.as_ref();
            let x = learn::features(
                physics.book,
                grid,
                &physics.k,
                physics.b,
                &physics.q,
                &v,
                pace,
                (c, u.issue),
            );
            let old = &fits[p].features[j];
            let factors = forests[p].factors(&[x.to_vec(), old.clone()], h as f64);
            let mut delta = vec![];
            for (k, &fresh) in x.iter().enumerate() {
                for &cut in &tree_keys[p].0[k] {
                    if (fresh > cut) != (old[k] > cut) {
                        delta.push(json!({"index":k,"old":old[k],"new":fresh,"cut":cut}));
                    }
                }
            }
            sum += (0.5 * v.count(pace) * factors[0]) as f32;
            parts.push(json!({"part":p,"oldBase":fits[p].count[j],"newBase":v.count(pace),"oldFactor":factors[1],"newFactor":factors[0],"crossed":delta}));
        }
        assert_eq!(sum as f64, saved);
        out.push(json!({"model":"Soon","utcDay":u.issue,"cell":c,"event":u.event.is_some(),"censusLogRatio":ratio,"matchesDirect":true,"parts":parts}));
    }
    assert_eq!(out.len(), 3);
    crate::pack::write_file(&crate::pack::result("boundaries.json"), &out)
}
