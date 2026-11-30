use apricot::{geometry::rectangle::Rectangle, render::RenderContext};
use nalgebra_glm::{vec2, Vec2, Vec4};

use crate::{
    flight_data::FlightData,
    hud::Theme,
    minimap::{Minimap, MINIMAP_PX, MINIMAP_RANGE},
};

use super::{widgets, ACCENT, HALO, TEXT, WAYPOINT};

/// Half the map's size [em]
const R: f32 = 8.0;

fn radius(t: &Theme) -> f32 {
    (R * t.em).round()
}

pub fn size(t: &Theme) -> f32 {
    2.0 * (t.pad + radius(t))
}

/// Heading-up map with the route still to fly on it
pub fn draw(
    renderer: &RenderContext,
    t: &Theme,
    rect: Rectangle,
    data: &FlightData,
    minimap: &Minimap,
) {
    widgets::draw_plate(renderer, rect);
    renderer.set_font(t.body);
    let route = data.nav.as_ref().map_or(&[][..], |n| &n.route[..]); // world (x, z) offsets from the plane [m]
    let heading = data.heading;
    let center = rect.pos + rect.size / 2.0;
    let r = radius(t);

    let square = Rectangle::new(center.x - r, center.y - r, 2.0 * r, 2.0 * r);
    let map_px = MINIMAP_PX as f32;
    renderer.draw_texture(
        minimap.minimap.texture,
        square,
        Rectangle::new(0.0, map_px, map_px, -map_px),
        Vec4::new(1.0, 1.0, 1.0, 1.0),
    );

    // Rotate world offsets so the plane's heading points up
    let (s, c) = heading.sin_cos();
    let to_screen =
        |d: Vec2| center + vec2(d.x * c + d.y * s, d.y * c - d.x * s) * (r / MINIMAP_RANGE);

    let dot = 0.25 * t.em;

    // Draw the waypoints in a route
    renderer.push_clip(square);
    let mut prev = center;
    for (i, &d) in route.iter().enumerate() {
        let p = to_screen(d);
        renderer.draw_line(prev, p, if i == 0 { 2.0 } else { 1.0 }, WAYPOINT);
        renderer.fill_rect(
            Rectangle::new(p.x - dot, p.y - dot, 2.0 * dot, 2.0 * dot),
            WAYPOINT,
        );
        prev = p;
    }
    renderer.pop_clip();

    // Draw the plane as a little chevron guy
    let s = 0.55 * t.em;
    widgets::draw_outline(
        renderer,
        &[
            center + vec2(0.0, -s),
            center + vec2(-0.85 * s, 0.85 * s),
            center + vec2(0.0, 0.4 * s),
            center + vec2(0.85 * s, 0.85 * s),
        ],
        2.0,
        ACCENT,
    );

    // Draw the north indicator
    // TODO: A triangle would look better
    let north = vec2(-heading.sin(), -heading.cos()); // screen space, y down
    let n_pos = center + north * (r - 0.9 * t.em);
    renderer.fill_circle(n_pos, 0.75 * s, HALO);
    let n_size = renderer.measure_text("N");
    renderer.draw_text(n_pos - n_size / 2.0, "N", TEXT);
}
