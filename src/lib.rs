//! The default project-wide definitions for the Isomancy engine.
//!
//! Games replace this crate with their own version, using Cargo's `[patch]`.

#![warn(missing_docs)]

use bytemuck::{Pod, Zeroable};
use isomancy_math::{HexSpace3D, Matrix, Space};

/// The world space.
///
/// Has a hexagonal basis and forms the foundation of the world.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Pod, Zeroable)]
pub struct WorldSpace;
impl Space<3> for WorldSpace {
    const BASIS: Matrix<3, 3> = HexSpace3D::BASIS;
}

/// Grid units spanned by the viewport's height at `zoom == 1.0`. Larger shows
/// more of the map; zoom scales it.
pub const BASE_VIEW_HEIGHT: f32 = 16.0;

/// Extra depth, in grid units, on both sides of the `look_at` point. It does not
/// shrink with the zoom, so tall geometry is not clipped when zoomed in. Anything
/// on screen up to `DEPTH_MARGIN / √3` (about 9 units) above the `look_at` point
/// fits.
pub const DEPTH_MARGIN: f32 = 16.0;
