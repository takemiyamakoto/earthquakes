//! Great-circle distance from a centroid to the nearest Natural Earth
//! ocean coastline. Independent of the ocean loading grid and tide model.
use crate::{verified, Error};
use curved_patches::{cross, dot, norm, scale, sub, V3};
use std::collections::BTreeMap;
use std::path::Path;

const RADIUS: f64 = 6371.;

fn point(lon: f64, lat: f64) -> V3 {
    let (s, c) = lat.to_radians().sin_cos();
    let (y, x) = lon.to_radians().sin_cos();
    [x * c, y * c, s]
}

struct Edge {
    a: V3,
    b: V3,
    normal: V3,
    west: f64,
    east: f64,
}

impl Edge {
    fn new([west, y, east, z]: [f64; 4]) -> Self {
        let a = point(west, y);
        let b = point(east, z);
        let n = cross(a, b);
        Self {
            a,
            b,
            normal: scale(n, 1. / norm(n)),
            west,
            east,
        }
    }

    /// The projected point belongs to the short arc if the great-circle
    /// tangents point toward it at both ends. Otherwise use a vertex.
    fn distance(&self, p: V3) -> f64 {
        let n = self.normal;
        if dot(p, cross(n, self.a)) > 0. && dot(p, cross(self.b, n)) > 0. {
            // Chord of the cross-track angle, stable near zero.
            let sine = dot(p, n).abs().min(1.);
            sine * (2. / (1. + (1. - sine * sine).sqrt())).sqrt()
        } else {
            norm(sub(p, self.a)).min(norm(sub(p, self.b)))
        }
    }

    /// Count crossings from the open ocean at the North Pole down this
    /// meridian. Edges run west to east with a half-open endpoint rule.
    fn crosses(&self, p: V3, lon: f64) -> bool {
        self.west <= lon && lon < self.east && dot(self.normal, p) < 0.
    }
}

struct Tile {
    edges: Vec<Edge>,
    center: V3,
    radius: f64,
    west: f64,
    east: f64,
}

impl Tile {
    fn new(edges: Vec<Edge>) -> Self {
        let center = edges[0].a;
        let mut west = 180_f64;
        let mut east = -180_f64;
        let mut radius = 0_f64;
        for edge in &edges {
            west = west.min(edge.west);
            east = east.max(edge.east);
            radius = radius
                .max(norm(sub(center, edge.a)))
                .max(norm(sub(center, edge.b)));
        }
        // A cap smaller than a hemisphere contains all short arcs joining
        // its vertices. Use chord lengths for the triangle inequality.
        assert!(radius < 1.);
        Self {
            edges,
            center,
            radius,
            west,
            east,
        }
    }
}

pub struct Coast(Vec<Tile>);

impl Coast {
    pub fn read(root: &Path) -> Result<Self, Error> {
        let manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(root.join("research/loading/coast.json"))?)?;
        let data = verified(
            &root.join(".cache/loading/coast.bin"),
            &manifest["outputs"]["coast.bin"],
        )?;
        if data.is_empty() || !data.len().is_multiple_of(16) {
            return Err("incorrect coast segment file length".into());
        }
        Ok(Self::index(data.chunks_exact(16).map(|row| {
            std::array::from_fn(|i| {
                f64::from(i32::from_le_bytes(
                    row[4 * i..4 * i + 4].try_into().unwrap(),
                )) / 1e7
            })
        })))
    }

    fn index(rows: impl IntoIterator<Item = [f64; 4]>) -> Self {
        let mut tiles = BTreeMap::new();
        for row in rows {
            let key = ((row[0] / 2.).floor() as i32, (row[1] / 2.).floor() as i32);
            tiles
                .entry(key)
                .or_insert_with(Vec::new)
                .push(Edge::new(row));
        }
        Self(tiles.into_values().map(Tile::new).collect())
    }

    /// Signed horizontal distance in km. Positive offshore, negative inland.
    pub fn km(&self, lat: f64, lon: f64) -> f64 {
        let lon = (lon + 180.).rem_euclid(360.) - 180.;
        let p = point(lon, lat);
        let mut inland = false;
        // Each tile center is itself a coastline vertex, hence an upper bound.
        let mut best = self
            .0
            .iter()
            .map(|t| norm(sub(p, t.center)))
            .fold(2., f64::min);
        for tile in &self.0 {
            if tile.west <= lon && lon < tile.east {
                for edge in &tile.edges {
                    inland ^= edge.crosses(p, lon);
                }
            }
            if norm(sub(p, tile.center)) <= best + tile.radius {
                for edge in &tile.edges {
                    best = best.min(edge.distance(p));
                }
            }
        }
        let km = 2. * (best / 2.).min(1.).asin() * RADIUS;
        if inland {
            -km
        } else {
            km
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interior_projection_and_endpoint() {
        let edge = Edge::new([-1., 0., 1., 0.]);
        for (lon, lat) in [(0., 1.), (2., 0.), (-2., 0.)] {
            let d = edge.distance(point(lon, lat));
            assert!((2. * (d / 2.).asin().to_degrees() - 1.).abs() < 1e-10);
        }
    }

    #[test]
    fn dateline_and_polar_land_have_no_artificial_edges() {
        let coast = Coast::index([
            [-180., 1., -179., 1.],
            [179., 1., 180., 1.],
            [-180., -1., -179., -1.],
            [179., -1., 180., -1.],
            [-179., -1., -179., 1.],
            [179., -1., 179., 1.],
        ]);
        for lon in [180., -180., 540.] {
            assert!((coast.km(0., lon) + 111.195).abs() < 0.001);
            assert!((coast.km(2., lon) - 111.195).abs() < 0.001);
        }
        let cap = Coast::index((-180..180).map(|x| [f64::from(x), -80., f64::from(x + 1), -80.]));
        assert!(cap.km(-90., 180.) < -1111.);
        assert!(cap.km(-70., 0.) > 1111.);
        assert!(cap.km(90., -30.) > 18000.);
    }
}
