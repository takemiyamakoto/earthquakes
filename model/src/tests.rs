use super::*;
use geometry::RADIUS;

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-8, "{actual} != {expected}");
}

#[test]
fn local_axes_and_nearest_centers_cross_the_dateline() {
    let center = unit(0., 179.5);
    let across = unit(0., -179.5);
    let frame = Frame::new(center);
    let degree = RADIUS * 1_f64.to_radians();
    let [x, y] = frame.xy(across);
    close(x, degree);
    close(y, 0.);
    let [x, y] = frame.xy(unit(1., 179.5));
    close(x, 0.);
    close(y, degree);
    assert_eq!(nearest(&[unit(0., -175.), center], across), 1);

    let events = [
        Event {
            point: center,
            depth: 15.,
        },
        Event {
            point: across,
            depth: 20.,
        },
    ];
    let groups = split(&[&events[0], &events[1]], 1, 1);
    close(latlon(groups[0].0)[1].abs(), 180.);
    let [major, minor, angle] = Frame::new(groups[0].0).footprint(&groups[0].1);
    close(major, degree / 2.);
    close(minor, 0.);
    close(angle, 0.);
}

#[test]
fn makoto_recovers_a_dipping_plane_and_bounds_extrapolation() {
    // On this small equatorial grid, projected coordinates round to x and y km.
    let frame = Frame::new(unit(0., 0.));
    let mut events = vec![];
    for x in -4..=4 {
        for y in -3..=3 {
            let (east, north) = (10. * x as f64, 10. * y as f64);
            events.push(Event {
                point: unit((north / RADIUS).to_degrees(), (east / RADIUS).to_degrees()),
                depth: 100. + 0.2 * east - 0.3 * north,
            });
        }
    }
    let plane = Plane::fit(&frame, &events.iter().collect::<Vec<_>>()).unwrap();
    close(plane.predict([17., -13.]), 107.3);
    close(plane.predict([-11., 6.]), 96.);
    close(plane.predict([0., 1000.]), 0.);
    close(plane.predict([0., -3000.]), 700.);
}

#[test]
fn hierarchy_conserves_support_and_routes_without_test_depths() {
    // Separate each broad region into two smaller, well-supported groups.
    let mut train = vec![];
    let mut test = vec![];
    for region in 0..BRANCHES[0] {
        for offset in [-0.25, 0.25] {
            let event = Event {
                point: unit(0., -170. + region as f64 * 20. + offset),
                depth: 30. + offset * 40.,
            };
            train.extend(vec![event.clone(); MIN_TRAIN]);
            test.push(event);
        }
    }
    let train: Vec<_> = train.iter().collect();
    let mut levels: [Level; BRANCHES.len()] = Default::default();
    let nodes = build(&train, &test.iter().collect::<Vec<_>>(), &mut levels).unwrap();
    assert!(levels[1].count > levels[0].count);
    for level in levels {
        assert_eq!(level.test.n, test.len());
    }

    fn check(nodes: &[Node], empty: &[Node], n_train: usize, n_test: usize) {
        assert_eq!(nodes.iter().map(|n| n.train).sum::<usize>(), n_train);
        assert_eq!(nodes.iter().map(|n| n.test.n).sum::<usize>(), n_test);
        assert_eq!(nodes.len(), empty.len());
        for (node, other) in nodes.iter().zip(empty) {
            assert!(node.train >= MIN_TRAIN);
            assert_eq!(node.train, other.train);
            assert_eq!(node.center, other.center);
            assert_eq!(node.spread, other.spread);
            assert_eq!(
                serde_json::to_value(&node.surface).unwrap(),
                serde_json::to_value(&other.surface).unwrap()
            );
            assert_eq!(node.plane.weights, other.plane.weights);
            assert_eq!(node.plane.bias, other.plane.bias);
            assert_eq!(node.plane.divisor, other.plane.divisor);
            assert_eq!(other.test.n, 0);
            if !node.children.is_empty() {
                check(&node.children, &other.children, node.train, node.test.n);
            }
        }
    }
    let mut unused: [Level; BRANCHES.len()] = Default::default();
    let empty = build(&train, &[], &mut unused).unwrap();
    check(&nodes, &empty, train.len(), test.len());
}

#[test]
fn pooled_mae_weights_events_equally_across_unequal_clusters() {
    let mut pooled = Errors::default();
    pooled.score(100., 70., 103., 160.);
    let mut others = Errors::default();
    others.score(30., 36., 30., 30.);
    others.score(30., 30., 21., 33.);
    pooled.add(others);
    let mae = pooled.mean();
    assert_eq!(mae.n, 3);
    close(mae.curve, 4.);
    close(mae.plane, 12.);
    close(mae.median, 21.);
}

#[test]
fn ten_km_refit_scores_both_models_on_the_same_subset() {
    let event = |depth| Event {
        point: unit(36., 140.),
        depth,
    };
    let mut train = vec![event(10.); MIN_TRAIN + 1];
    train.extend(vec![event(30.); MIN_TRAIN]);
    let mut level = [Level::default()];
    let nodes = build(
        &train.iter().collect::<Vec<_>>(),
        &[&event(10.), &event(30.), &event(50.)],
        &mut level,
    )
    .unwrap();
    assert_eq!(nodes[0].at_ten, MIN_TRAIN + 1);
    assert_eq!(nodes[0].test.n, 3);
    close(nodes[0].test.plane, 20.);
    close(nodes[0].test.median, 20.);
    let alt = &level[0].sensitivity;
    assert_eq!(alt.n, 2);
    // build accumulates absolute errors before the final division by n.
    close(alt.refit, 20.);
    close(alt.original, 60.);
    close(alt.curve_original, 60.);
    close(alt.curve_refit, 20.);
}
