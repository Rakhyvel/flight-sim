use apricot::terrain::noise::value_noise;
use nalgebra_glm::{smoothstep, vec3, DVec3};

use crate::{
    scenario::WeatherConfig,
    units::{G, MS_PER_KT},
};

// How far above the ground the surface wind is
const WIND_REPORT_HEIGHT: f64 = 10.0;
const SEA_LEVEL_PRESSURE: f64 = 101_325.0; // [Pa]
const R_AIR: f64 = 287.05; // [J/(kg K)]
const LAPSE_RATE: f64 = 0.0065; // [K/m]
const TROPOPAUSE: f64 = 11_000.0; // [m]

// TODO: a static, mass-consistent wind field (like WindNinja), then advect temperature and moisture, and render clouds from moisture
pub struct Weather {
    sea_level_temp: f64, // [K]
    surface_wind: DVec3, // [m/s]
    gust_speed: f64,     // [m/s]
    clock: f64,
}

impl Weather {
    pub fn new(config: &WeatherConfig) -> Self {
        Self {
            sea_level_temp: config.temp_c + 273.15,
            surface_wind: config.wind(),
            gust_speed: config.gust_kt * MS_PER_KT,
            clock: 0.0,
        }
    }

    pub fn update(&mut self, dt: f64) {
        self.clock += dt;
    }

    /// The temperature at `altitude` [m] above sea level, in K
    pub fn temperature_at(&self, altitude: f64) -> f64 {
        self.sea_level_temp - LAPSE_RATE * altitude.min(TROPOPAUSE)
    }

    pub fn density_at(&self, altitude: f64) -> f64 {
        let temp = self.temperature_at(altitude);
        let above_tropoause = (altitude - TROPOPAUSE).max(0.0);
        let pressure = SEA_LEVEL_PRESSURE
            * (temp / self.sea_level_temp).powf(G / (R_AIR * LAPSE_RATE)) // thins as it cools
            * (-G * above_tropoause / (R_AIR * temp)).exp(); // then thins at a steady temp
        pressure / (R_AIR * temp)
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

    pub fn air_at(&self, pos: DVec3, ground_height: f64) -> Air {
        Air {
            wind: self.wind_at(pos, ground_height),
            density: self.density_at(pos.y),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Air {
    pub wind: DVec3,
    pub density: f64,
}

#[cfg(test)]
mod tests {
    use crate::units::SEA_LEVEL_AIR_DENSITY;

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

    #[test]
    fn a_standard_day_matches_the_standard_atmosphere() {
        let weather = Weather::new(&WeatherConfig::default());
        assert!((weather.density_at(0.0) - 1.225).abs() < 0.001);
        assert!((weather.density_at(3000.0) - 0.909).abs() < 0.002); // from the standard atmosphere table
    }

    #[test]
    fn hot_air_is_thinner() {
        let hot = Weather::new(&WeatherConfig {
            temp_c: 35.0,
            ..Default::default()
        });
        assert!(hot.density_at(0.0) < 0.95 * SEA_LEVEL_AIR_DENSITY);
    }
}
