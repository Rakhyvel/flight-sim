use std::error::Error;

use apricot::mesh::MeshData;
use nalgebra_glm::{vec3, Vec3};
use serde::Deserialize;

use crate::runway_model::push_sprite;

/// A row of the HYG star catalog
#[derive(Deserialize)]
struct Row {
    id: u32,
    ra: f32,
    dec: f32,
    mag: f32,
    ci: Option<f32>,
}

/// Load the stars into their meshes
pub fn star_mesh(path: &str) -> Result<MeshData, Box<dyn Error>> {
    // Don't load stars dimmer than this
    const FAINTEST_MAGNITUDE: f32 = 6.5;

    let mut mesh = MeshData::default();
    for row in csv::Reader::from_path(path)?.deserialize() {
        let row: Row = row?;
        if row.id == 0 || row.mag > FAINTEST_MAGNITUDE {
            continue; // 0 is the sun
        }
        let (ra, dec) = ((row.ra * 15.0).to_radians(), row.dec.to_radians());
        let dir = vec3(dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin());
        let brightness = 10f32.powf(-0.2 * row.mag);
        push_sprite(
            &mut mesh,
            dir,
            star_color(row.ci.unwrap_or(0.6)) * brightness,
        );
    }
    Ok(mesh)
}

/// Roughly what color a star with B-V index `bv` looks, with a luminance of 1
fn star_color(bv: f32) -> Vec3 {
    let blue = vec3(0.65, 0.75, 1.0);
    let white = vec3(1.0, 0.95, 0.9);
    let orange = vec3(1.0, 0.7, 0.45);
    let c = if bv < 0.4 {
        blue.lerp(&white, ((bv + 0.4) / 0.8).clamp(0.0, 1.0))
    } else {
        white.lerp(&orange, ((bv - 0.4) / 1.6).clamp(0.0, 1.0))
    };
    c / c.dot(&vec3(0.2126, 0.7152, 0.0722))
}
