use nalgebra_glm::{vec2, Vec2, Vec3};

use crate::{
    airplane::Airplane,
    control::Controls,
    waypoint::{self, Route},
    weather::Weather,
    world::World,
};

/// Snapshot of the current flight data
pub struct FlightData {
    pub pitch: f32,
    pub roll: f32,
    pub heading: f32,
    /// Above sea level [m]
    pub altitude: f32,
    /// Bottom of the wheels above ground [m]
    pub height_above_ground: f32,
    pub airspeed: f32,
    pub ground_speed: f32,
    /// [m/s]
    pub vertical_speed: f32,

    pub throttle: f32,
    pub brakes: f32,
    /// Flap lever and actual flap position [deg]. None for planes without flaps
    pub flaps: Option<(f32, f32)>,
    pub trim: f32,
    pub trimming: bool,

    /// A point the plane is flying toward, relative to the floating origin. None when not moving
    pub flight_path_point: Option<Vec3>,
    pub nav: Option<NavData>,

    /// Slip ball angle off center [rad], + = right
    pub slip: f32,
    /// [rad/s], + = turning right
    pub turn_rate: f32,

    pub fuel: f32,      // [kg]
    pub fuel_flow: f32, // [kg/s]
}

pub struct NavData {
    pub name: String,
    /// Compass bearing to the waypoint [rad]
    pub bearing: f32,
    pub distance: f32,
    /// At this ground speed [s]
    pub time_to_go: Option<f32>,
    /// Altitude to cross at [m]
    pub target_altitude: Option<f32>,
    /// Flight path angle that gets us to the altitude [rad]
    pub target_path: Option<f32>,
    /// The waypoints still to fly, as world (x, z) offsets from the plane [m]
    pub route: Vec<Vec2>,
}

impl FlightData {
    pub fn gather(
        plane: &Airplane,
        controls: &Controls,
        world: &World,
        weather: &Weather,
        route: &Route,
    ) -> Self {
        let (ground, _) = world.ground(plane.pos.x, plane.pos.z);
        let airspeed = (plane.vel - weather.wind_at(plane.pos, ground as f64)).norm();
        let ground_speed = vec2(plane.vel.x, plane.vel.z).norm();

        const FLIGHT_PATH_MARKER_DISTANCE: f64 = 2000.0; // [m]
        let flight_path_point = (plane.vel.norm() > 5.0).then(|| {
            world
                .origin
                .relative(plane.pos + plane.vel / plane.vel.norm() * FLIGHT_PATH_MARKER_DISTANCE)
        });

        Self {
            pitch: plane.pitch() as f32,
            roll: plane.roll() as f32,
            heading: plane.heading() as f32,
            altitude: plane.pos.y as f32,
            height_above_ground: (plane.pos.y - ground as f64 - plane.gear_height()) as f32,
            airspeed: airspeed as f32,
            ground_speed: ground_speed as f32,
            vertical_speed: plane.vel.y as f32,
            throttle: controls.throttle,
            brakes: controls.brakes,
            flaps: plane
                .flap_angles()
                .map(|(lever, actual)| (lever as f32, actual as f32)),
            trim: plane.trim_fraction(),
            trimming: controls.trim_dir != 0.0,
            flight_path_point,
            nav: NavData::gather(plane, ground_speed, route),
            slip: plane.slip() as f32,
            turn_rate: plane.turn_rate() as f32,
            fuel: plane.fuel() as f32,
            fuel_flow: plane.fuel_flow() as f32,
        }
    }
}

impl NavData {
    fn gather(plane: &Airplane, ground_speed: f64, route: &Route) -> Option<Self> {
        let upcoming = route.upcoming();
        let wp = upcoming.first()?;
        let (bearing, distance) = waypoint::bearing_distance(plane.pos, wp.pos);

        Some(Self {
            name: wp.name.clone(),
            bearing: bearing as f32,
            distance: distance as f32,
            time_to_go: (ground_speed > 1.0).then(|| (distance / ground_speed) as f32),
            target_altitude: wp.altitude.map(|a| a as f32),
            target_path: wp
                .altitude
                .map(|a| (a - plane.pos.y).atan2(distance) as f32),
            route: upcoming
                .iter()
                .map(|w| {
                    vec2(
                        (w.pos.x - plane.pos.x) as f32,
                        (w.pos.y - plane.pos.z) as f32,
                    )
                })
                .collect(),
        })
    }
}
