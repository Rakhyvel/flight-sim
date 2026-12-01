use nalgebra_glm::DVec3;

use crate::scenario::WeatherConfig;

// TODO: a static, mass-consistent wind field (like WindNinja), then advect temperature and moisture, and render clouds from moisture
pub struct Weather {
    /// Everywhere all at once
    wind: DVec3,
}

impl Weather {
    pub fn new(config: &WeatherConfig) -> Self {
        Self {
            wind: config.wind(),
        }
    }

    pub fn wind_at(&self, _pos: DVec3) -> DVec3 {
        self.wind
    }
}
