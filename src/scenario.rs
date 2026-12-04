use std::{collections::HashMap, f64::consts::PI};

use nalgebra_glm::{vec3, DMat3, DVec3, Mat3, Vec3};
use serde::Deserialize;

const SPRING_EQUINOX_DAY: f64 = 80.0;
const AXIAL_TILT: f64 = 0.4091;
const DAYS_PER_YEAR: f64 = 365.25;

use crate::{
    config::AirplaneConfig,
    hud::{Mood, Notice},
    units::MS_PER_KT,
};

#[derive(Deserialize)]
pub struct Scenario {
    pub title: String,
    pub description: String,
    /// Name of a region, in regions.toml
    pub region: String,
    /// File name in assets/planes, without the .toml
    pub plane: String,
    /// How full the tanks start, 0 to 1
    #[serde(default = "full_tanks")]
    pub fuel_fraction: f64,
    /// Load on the plane's stations by name [kg]
    #[serde(default)]
    pub station_loads: HashMap<String, f64>,
    /// Local solar time [h]
    pub time_of_day: f64,
    #[serde(default = "spring_equinox")]
    pub day_of_year: f64, // TODO: Should be i32?
    pub start: Start,
    /// Name of the runway to land on
    pub land: String,
    /// Landmarks to fly past in order
    #[serde(default, rename = "sight")]
    pub sights: Vec<Sight>,
    pub rescue: Option<RescueSetup>,
    #[serde(default)]
    pub weather: WeatherConfig,
}

fn full_tanks() -> f64 {
    1.0
}

fn spring_equinox() -> f64 {
    SPRING_EQUINOX_DAY
}

/// Where the plane is when the scenario begins
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Start {
    /// Stopped on `runway`, ready to take off
    Runway { runway: String },
    /// Lined up with the landing runway
    Final {
        /// How far out from the runway
        distance_nm: f64,
        /// How far above the runway
        height_ft: f64,
        speed_kt: f64,
    },
    // TODO: Be able to start mid-air at some (lat/lon/alt, vel)
}

#[derive(Deserialize)]
pub struct Sight {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    /// Passing within this far counts as seeing it [m]
    #[serde(default = "default_sight_radius")]
    pub radius_m: f64,
    /// Altitude to pass at [ft, above sea level]
    pub altitude_ft: Option<f64>,
}

fn default_sight_radius() -> f64 {
    800.0
}

#[derive(Deserialize)]
pub struct RescueSetup {
    pub area: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(default = "default_search_radius")]
    pub search_radius_m: f64,
    /// Length of flat strip to look for at sea level, longer up high [m]
    pub clearing_length_m: Option<f64>,
    #[serde(default = "one_hiker")]
    pub num_hikers: u32,
    #[serde(default = "default_hiker_kg")]
    pub kg_per_hiker: f64,
    /// The plane's station they sit in
    pub station: String,
}

fn default_search_radius() -> f64 {
    4000.0
}

fn one_hiker() -> u32 {
    1
}

fn default_hiker_kg() -> f64 {
    120.0 // just down right irresponsible
}

#[derive(Deserialize)]
#[serde(default)]
pub struct WeatherConfig {
    pub wind_kt: f64,
    pub wind_from_deg: f64,
    pub gust_kt: f64,
    /// The temperature at sea level, cooler with height
    pub temp_c: f64,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            wind_kt: 0.0,
            wind_from_deg: 0.0,
            gust_kt: 0.0,
            temp_c: 15.0, // standard day
        }
    }
}

impl WeatherConfig {
    pub fn wind(&self) -> DVec3 {
        let from = self.wind_from_deg.to_radians();
        let toward_from = vec3(from.sin(), 0.0, -from.cos());
        -toward_from * self.wind_kt * MS_PER_KT
    }
}

impl Scenario {
    /// Read a scenario file
    pub fn try_load(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        toml::from_str(&text).map_err(|e| format!("{path}: {e}"))
    }

    /// Read a scenario file or die trying
    pub fn load(path: &str) -> Self {
        Self::try_load(path).unwrap_or_else(|e| panic!("{e}"))
    }

    /// The plane to fly, fresh from its file
    pub fn plane_config(&self) -> AirplaneConfig {
        let path = self.plane_path();
        AirplaneConfig::load(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// The title and description, for before the flight
    pub fn briefing(&self) -> Notice {
        Notice {
            title: self.title.clone(),
            lines: self
                .description
                .lines()
                .map(|line| (line.to_string(), Mood::Plain))
                .collect(),
        }
    }

    pub fn plane_path(&self) -> String {
        format!("assets/planes/{}.toml", self.plane)
    }

    pub fn objectives(&self) -> Vec<String> {
        let start = match &self.start {
            Start::Runway { runway } => format!("Take off from {runway}"),
            Start::Final {
                distance_nm,
                height_ft,
                speed_kt,
            } => format!(
                "Start {distance_nm}nm out on final, {height_ft:.0}' up at {speed_kt:.0} kt"
            ),
        };
        let sights = self.sights.iter().map(|s| match s.altitude_ft {
            Some(ft) => format!("Fly past {} at {ft:.0}'", s.name),
            None => format!("Fly past {}", s.name),
        });
        let rescue = self.rescue.iter().map(|r| match r.num_hikers {
            1 => format!("Find the hiker near {} and pick them up", r.area),
            n => format!("Find the {n} hikers near {} and pick them up", r.area),
        });
        std::iter::once(start)
            .chain(sights)
            .chain(rescue)
            .chain([format!("Land on {}", self.land)])
            .collect()
    }
}

fn sun_among_stars(day_of_year: f64) -> (f64, f64) {
    let orbit_angle = (day_of_year - SPRING_EQUINOX_DAY) / DAYS_PER_YEAR * 2.0 * PI;
    let right_ascension = (AXIAL_TILT.cos() * orbit_angle.sin()).atan2(orbit_angle.cos());
    let declination = (AXIAL_TILT.sin() * orbit_angle.sin()).asin();
    (right_ascension, declination)
}

fn solar_hour_angle(hours: f64) -> f64 {
    (hours - 12.0) / 24.0 * 2.0 * PI
}

fn sky_direction(latitude: f64, declination: f64, hour_angle: f64) -> DVec3 {
    let lat = latitude.to_radians();
    let up = lat.sin() * declination.sin() + lat.cos() * declination.cos() * hour_angle.cos();
    let east = -declination.cos() * hour_angle.sin();
    let north = lat.cos() * declination.sin() - lat.sin() * declination.cos() * hour_angle.cos();
    vec3(east, up, -north)
}

/// Get the direction toward the sun given the date, time, and latitude
pub fn sun_direction(latitude: f64, day_of_year: f64, hours: f64) -> Vec3 {
    let (_, declination) = sun_among_stars(day_of_year);
    sky_direction(latitude, declination, solar_hour_angle(hours)).cast()
}

pub fn star_rotation(latitude: f64, day_of_year: f64, hours: f64) -> Mat3 {
    let (sun_ra, _) = sun_among_stars(day_of_year);
    let meridian_ra = sun_ra + solar_hour_angle(hours);
    let at = |ra: f64, dec: f64| sky_direction(latitude, dec, meridian_ra - ra);
    DMat3::from_columns(&[at(0.0, 0.0), at(0.5 * PI, 0.0), at(0.0, 0.5 * PI)]).cast()
}

pub fn list_scenarios(dir: &str) -> Vec<(String, Result<Scenario, String>)> {
    let mut paths: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
                .map(|path| path.to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let scenario = Scenario::try_load(&path);
            (path, scenario)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_scenario_file_reads() {
        for (_, scenario) in list_scenarios("scenarios") {
            match scenario {
                Ok(s) => drop(s.plane_config()), // panics if the plane file is broken
                Err(e) => panic!("{e}"),
            }
        }
    }

    #[test]
    fn sun_follows_latitude_and_season() {
        // The sun rises due east at 6, highest at noon, 90 - latitude up, due south at the equinox
        let rise = sun_direction(40.0, SPRING_EQUINOX_DAY, 6.0);
        assert!(rise.y.abs() < 1e-3 && rise.x > 0.999);
        let noon = sun_direction(40.0, SPRING_EQUINOX_DAY, 12.0);
        assert!((noon.y.asin().to_degrees() - 50.0).abs() < 0.1);
        assert!(noon.z > 0.0 && noon.x.abs() < 1e-6);

        // The sun is higher, and still up after 19:00 in midsummer
        let summer_noon = sun_direction(40.0, 172.0, 12.0);
        assert!((summer_noon.y.asin().to_degrees() - 73.4).abs() < 0.2);
        assert!(sun_direction(40.0, 172.0, 19.25).y > 0.0);
        assert!(sun_direction(40.0, 172.0, 19.6).y < 0.0);
    }

    #[test]
    fn stars_turn_with_the_sun() {
        // The north celestial pole sits due north, as high as the latitude, at any time
        let pole = star_rotation(40.0, 200.0, 3.7) * vec3(0.0, 0.0, 1.0);
        assert!((pole.y.asin().to_degrees() - 40.0).abs() < 1e-3);
        assert!(pole.z < 0.0 && pole.x.abs() < 1e-5);

        // The sun's place among the stars lands right where sun_direction puts it
        for (day, hours) in [(80.0, 9.0), (172.0, 15.5), (300.0, 7.0)] {
            let (ra, dec) = sun_among_stars(day);
            let among = vec3(dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin()).cast::<f32>();
            let seen = star_rotation(40.0, day, hours) * among;
            assert!((seen - sun_direction(40.0, day, hours)).norm() < 1e-5);
        }
    }
}
