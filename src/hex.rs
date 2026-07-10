//! Flat-top hex-grid geometry, shared by the ground grid and tower placement so
//! they always agree. The origin is a hex *center*.

use bevy::math::Vec3;

pub const SQRT3: f32 = 1.732_050_8;
/// Horizontal distance between adjacent hex columns.
const COL_SPACING: f32 = 1.5;

/// World center of the hex at offset coordinates `(col, row)`.
pub fn hex_center(col: i32, row: i32) -> Vec3 {
    // Odd columns are shifted half a row so the tiles tessellate; the origin
    // (col 0, even) is unshifted and therefore a true hex center.
    let offset = if col.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
    Vec3::new(col as f32 * COL_SPACING, 0.0, (row as f32 + offset) * SQRT3)
}

/// Snap a world position (XZ) to the center of the nearest hex.
pub fn snap_to_hex(world: Vec3) -> Vec3 {
    let col = (world.x / COL_SPACING).round() as i32;
    let offset = if col.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
    let row = (world.z / SQRT3 - offset).round() as i32;
    hex_center(col, row)
}
