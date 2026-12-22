//! Epicenters live on a sphere. Each latent group has its own tangent frame.
use crate::Event;
use std::f64::consts::FRAC_PI_2;

pub const RADIUS: f64 = 6371.0;
pub type Point = [f64; 3];

pub fn unit(lat: f64, lon: f64) -> Point {
    let (s, c) = lat.to_radians().sin_cos();
    let (u, v) = lon.to_radians().sin_cos();
    [c * v, c * u, s]
}

pub fn latlon(p: Point) -> [f64; 2] {
    [
        p[2].clamp(-1., 1.).asin().to_degrees(),
        p[1].atan2(p[0]).to_degrees(),
    ]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn mean(events: &[&Event]) -> Point {
    let mut p = [0.; 3];
    for event in events {
        for (x, y) in p.iter_mut().zip(event.point) {
            *x += y;
        }
    }
    let len = dot(p, p).sqrt();
    if len < 1e-9 {
        events[0].point
    } else {
        p.map(|x| x / len)
    }
}

pub fn nearest(centers: &[Point], point: Point) -> usize {
    (0..centers.len())
        .min_by(|&a, &b| dot(centers[b], point).total_cmp(&dot(centers[a], point)))
        .unwrap()
}

/// Farthest-first spherical k-means. Remove unsupported groups and reassign
/// their observations. The final centers route unseen events without depth.
pub fn split<'a>(events: &[&'a Event], k: usize, min: usize) -> Vec<(Point, Vec<&'a Event>)> {
    let mut centers = vec![mean(events)];
    while centers.len() < k.min(events.len() / min) {
        let distance = |p| 1. - dot(centers[nearest(&centers, p)], p);
        let next = events
            .iter()
            .map(|e| e.point)
            .max_by(|&p, &q| distance(p).total_cmp(&distance(q)))
            .unwrap();
        if distance(next) < 1e-10 {
            break;
        }
        centers.push(next);
    }
    let mut previous = vec![];
    let mut rounds = 0;
    loop {
        let mut groups = vec![vec![]; centers.len()];
        let ids: Vec<_> = events
            .iter()
            .map(|event| nearest(&centers, event.point))
            .collect();
        for (event, &id) in events.iter().zip(&ids) {
            groups[id].push(*event);
        }
        let smallest = (0..groups.len()).min_by_key(|&i| groups[i].len()).unwrap();
        if groups.len() > 1 && groups[smallest].len() < min {
            centers.remove(smallest);
            previous.clear();
            rounds = 0;
            continue;
        }
        if ids == previous || rounds == 150 {
            return centers.into_iter().zip(groups).collect();
        }
        previous = ids;
        centers = groups.iter().map(|g| mean(g)).collect();
        rounds += 1;
    }
}

pub struct Frame {
    east: Point,
    north: Point,
    center: Point,
}

impl Frame {
    pub fn new(center: Point) -> Self {
        let [lat, lon] = latlon(center);
        let (s, c) = lat.to_radians().sin_cos();
        let (u, v) = lon.to_radians().sin_cos();
        Self {
            center,
            east: [-u, v, 0.],
            north: [-s * v, -s * u, c],
        }
    }

    // Azimuthal equidistant projection, in kilometers.
    pub fn xy(&self, point: Point) -> [f64; 2] {
        let (x, y) = (dot(point, self.east), dot(point, self.north));
        let r = x.hypot(y);
        if r < 1e-14 {
            return [0., 0.];
        }
        let k = RADIUS * r.atan2(dot(point, self.center)) / r;
        [k * x, k * y]
    }

    /// Principal spreads of training epicenters about the group center.
    /// This is a descriptive footprint, not a confidence contour.
    pub fn footprint(&self, events: &[&Event]) -> [f64; 3] {
        let (mut xx, mut xy, mut yy) = (0., 0., 0.);
        for event in events {
            let [x, y] = self.xy(event.point);
            xx += x * x;
            xy += x * y;
            yy += y * y;
        }
        let spread = (xx - yy).hypot(2. * xy);
        let scale = 2. * events.len() as f64;
        let angle = (2. * xy).atan2(xx - yy) / 2.;
        debug_assert!(angle.abs() <= FRAC_PI_2);
        [
            ((xx + yy + spread) / scale).sqrt(),
            ((xx + yy - spread).max(0.) / scale).sqrt(),
            angle,
        ]
    }
}
