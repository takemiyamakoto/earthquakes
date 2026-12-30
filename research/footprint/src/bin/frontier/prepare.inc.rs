// Appended only to the temporary copy of network.rs. This gives access to
// the frozen model's private training routines without modifying that model.
pub fn prepare_frontier(grid: &Grid, inputs: &[Epicenter]) -> Result<()> {
    let (_, mut real) = pairs(grid, inputs, false, true)?;
    let (windows, mut flat) = pairs(grid, inputs, true, true)?;
    let n = grid.len();
    assert_eq!((n, real.len(), flat.len()), (73336, 12, 12));
    for (k, (a, b)) in real.iter_mut().zip(&flat).enumerate() {
        assert_eq!(a.issue, FIRST + 2 * k as i64);
        assert_eq!(a.issue, b.issue);
        assert_eq!(a.h, b.h);
        assert_eq!(a.y, b.y);
        assert_eq!(a.y.iter().sum::<usize>() == 0, a.issue == ISSUE);
        // Activity ignores the shape offset, but the shared projection
        // function indexes this column before deciding which mode to use.
        a.offset = vec![0.; n];
    }
    let dest = root().join(".cache/footprint/frontier-v1");
    fs::create_dir_all(&dest)?;
    // The original checkpoints remain fixed for every prefix. Only the
    // coefficients are refitted. No future period enters a gradient.
    let settings = |mode, updates, strength| Fit {
        beta: [0.; WIDTH],
        mode,
        updates,
        strength,
        boundary: 1.,
    };
    for end in 1..real.len() {
        let issue = real[end].issue;
        assert!(real[..end].iter().all(|w| w.issue + 2 <= issue));
        let mut activity = settings(Mode::Activity, 16, 1.);
        let mut fixed = settings(Mode::Linked, 32, 1.);
        let mut incremental = settings(Mode::Depth, 8, 0.5);
        calibrate(&windows[..=end], &mut flat[..=end], end);
        activity.refit(&real[..end]);
        fixed.refit(&flat[..end]);
        let extra = incremental_data(&real[..=end], &flat[..=end], &fixed, &activity);
        incremental.refit(&extra[..end]);
        let active = activity.apply(&real[end], &[]);
        let base = &extra[end].h;
        let added = incremental.apply(&extra[end], base);
        let mut bytes = Vec::with_capacity(12 * n);
        for map in [&added, &active, base] {
            assert_eq!(map.len(), n);
            assert!((map.iter().sum::<f64>() - 1.).abs() < 1e-6);
            for &v in map {
                let f = v as f32;
                assert!(f.is_finite() && f > 0.);
                bytes.extend_from_slice(&f.to_le_bytes());
            }
        }
        fs::write(dest.join(format!("{issue}.bin")), bytes)?;
        eprintln!(
            "Network {issue}, fitted on {end} completed pairs through {}",
            issue - 1
        );
    }
    Ok(())
}
