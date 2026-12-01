use apricot::terrain::noise::value_noise;
use nalgebra_glm::{smoothstep, vec3, DVec3};

use crate::{scenario::WeatherConfig, units::MS_PER_KT};

// How far above the ground the surface wind is
const WIND_REPORT_HEIGHT: f64 = 10.0;

// TODO: a static, mass-consistent wind field (like WindNinja), then advect temperature and moisture, and render clouds from moisture
pub struct Weather {
    surface_wind: DVec3, // [m/s]
    gust_speed: f64,     // [m/s]
    clock: f64,
}

impl Weather {
    pub fn new(config: &WeatherConfig) -> Self {
        Self {
            surface_wind: config.wind(),
            gust_speed: config.gust_kt * MS_PER_KT,
            clock: 0.0,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.clock += dt;
    }

    pub fn wind_at(&self, pos: DVec3, ground_height: f64) -> DVec3 {
        // How fast the wind picks up with height
        const SHEAR_EXPONENT: f64 = 1.0 / 7.0;
        // Above this the ground stops slowing the wind down [m above ground]
        const BOUNDARY_LAYER_TOP: f64 = 1000.0;
        // Size of the biggest gusts [m]
        const GUST_SIZE: f32 = 300.0;

        let height = (pos.y - ground_height).clamp(0.0, BOUNDARY_LAYER_TOP);
        let shear = (height / WIND_REPORT_HEIGHT).powf(SHEAR_EXPONENT);

        let drifted = pos - self.surface_wind * self.clock;
        let eddy = |seed| {
            let n = value_noise(drifted.x as f32, drifted.z as f32, 1.0 / GUST_SIZE, 3, seed);
            2.8 * n as f64 - 1.0
        };
        let stirred = 1.0 - smoothstep(0.7 * BOUNDARY_LAYER_TOP, BOUNDARY_LAYER_TOP, height);
        let gust = vec3(eddy(1), 0.5 * eddy(2), eddy(3)) * self.gust_speed * stirred;

        (self.surface_wind + gust) * shear
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_picks_up_with_height() {
        let weather = Weather::new(&WeatherConfig {
            wind_kt: 10.0,
            ..Default::default()
        });
        let speed_at = |height: f64| weather.wind_at(vec3(0.0, height, 0.0), 0.0).norm();
        assert_eq!(speed_at(0.0), 0.0);
        assert!((speed_at(WIND_REPORT_HEIGHT) - 10.0 * MS_PER_KT).abs() < 1e-9);
        assert!(speed_at(500.0) > 1.5 * speed_at(WIND_REPORT_HEIGHT));
    }
}
