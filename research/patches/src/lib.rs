//! Latent mixtures of curved patches in three dimensions.
//!
//! Nothing here knows about earthquakes. A patch is a normalized density
//! concentrated around a quadratic graph over its own tangent plane, so it
//! can stand vertically or overturn. Three nested shapes share one fitting
//! procedure, which makes ablations exact:
//!
//! * `Blob`   an isotropic Gaussian, with no orientation
//! * `Flat`   a full-covariance Gaussian, equivalent to a noisy plane
//! * `Curved` the same with quadratic bending of the plane
//!
//! makoto-learn proposes the graph coefficients. This crate supplies the
//! latent memberships, frames, noise scales and model selection.

pub mod linalg;
pub mod mixture;
pub mod parallel;
pub mod patch;
pub mod regress;
pub mod rng;
pub mod seams;

pub use linalg::{add, cross, dot, norm, scale, sub, V3};
pub use mixture::{Config, Mixture};
pub use patch::{Patch, Shape};
