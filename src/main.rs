use apricot::{
    app::{run, App, AppConfig, Scene, SceneCommand},
    audio::SynthStream,
    error::Error,
    input::Scancode,
    mesh::MeshData,
    opengl::DrawOptions,
    render::{
        assets::{MeshId, ProgramId},
        lighting::DirectionalLight,
        RenderContext,
    },
};
use nalgebra_glm::{vec2, vec3, vec4, DVec2, I32Vec2, Mat4, Vec3};

use crate::{
    airplane::Airplane,
    atmosphere::Atmosphere,
    chase_camera::ChaseCamera,
    control::Controls,
    engine_sound::EngineSound,
    flight_data::FlightData,
    heightmap::Heightmap,
    hud::Hud,
    judge::{Judge, Objective},
    landing::Landing,
    menu::Menu,
    minimap::Minimap,
    rescue::Rescue,
    scenario::{star_rotation, sun_direction, Scenario, Start},
    tour::Tour,
    units::{MS_PER_KT, M_PER_FT, M_PER_NM},
    waypoint::{Route, Waypoint, WaypointKind},
    weather::Weather,
    world::{World, RENDER_DISTANCE},
};

/// Concat a bunch of glsl files together to form a full shader. Prepends the version
macro_rules! glsl {
    ($($file:literal),+ $(,)?) => {
        concat!("#version 330 core\n", $(include_str!($file), "\n"),+)
    };
}

mod airplane;
mod airport;
mod atmosphere;
mod chase_camera;
mod config;
mod control;
mod engine_sound;
mod flight_data;
mod heightmap;
mod hud;
mod judge;
mod landing;
mod mass;
mod menu;
mod minimap;
mod overview;
mod plane_model;
mod region;
mod rescue;
mod runway_model;
mod scenario;
mod stars;
mod terrain_color;
mod tiles;
mod tour;
mod units;
mod waypoint;
mod weather;
mod world;

const LOADS_PER_FRAME: usize = 1;
const SUN_STEP_SECS: f64 = 15.0;

/// How long the briefing stays up [s]
const BRIEFING_TIME: f64 = 10.0;

// todo:
// - [x] good aero model
//     - [x] wieselsberger ground effect w/ elevator downwash
//     - [ ] engine torque and P-factor
//     - [x] cm_alpha_dot term
// - [x] joystick
//     - [x] trim
//     - [ ] wing leveler for big airplanes
// - [x] better plane model
//     - [x] c to free mouse orbit, and joystick hat
//     - [x] z to zoom in along  where the plane is pointing
// - [x] better worldgen model (USGS 1 arcsec 300km^2 maps, hawaii, denver, etc)
//     - [x] mini map that's stylized like a real map
//     - [ ] zoom in and out with [ and ]
//     - [ ] make it more like an FMS, display the route name, range, ETE here, and let the player reprogram it
//     - [ ] remove GS, RA, HDG. Move VS to PFD
//     - [ ] show the search radius for rescues on the map
//     - [ ] water above sea level, I feel like _i_ can tell where there should be water, it's really flat and in a valley, so hopefully an algorithm can too
//     - [ ] seamless flight between two regions' tiffs, OR >=750km^2 maps
//     - [ ] climate, so that AZ looks hot/dry, CA/CO look cool/dry, HI looks hot/wet. could probably just interpolate fixed city climate averages
//     - [ ] small faint line for the real horizon
// - [ ] weather, wind, time of day
//     - [x] distance haze, fog
//     - [ ] Higher LOD shadow maps for the airplane, maybe cascading shadow maps
//     - [x] actual times of day that change in real time
//     - [x] sun path determined by actual latitude and day of year
//     - [ ] night time, stars, moon phase and light, runway point lights (needs small support from apricot for multiple point lights?)
//     - [x] atmospheric effects (golden hour, overcast skies, sunrise, sunset)
//     - [ ] rain, wind, upwelling from mountains, actual raindrops when raining?
//     - [x] temperature affects air density
//     - [ ] volumetric clouds that move with the wind and exist where they would exist
//     - [x] water should look like water (reflection, refraction, waves, etc)
//     - [x] terrain textures, not just a solid color (sat imagery?)
//     - [ ] vegetation/rock scatter based on the actual biomes designated by terrain_color (move biomes out to its own thing, so that vegetation and color read from it?)
//     - [ ] prop blur
//     - [ ] control surface deflection? wing flex?
// - [x] camera jitter and g-force lag
// - [x] water/ground collision
// - [x] airports
//     - [x] load airports and runways from ourairports csvs
//     - [ ] display the runways based on their surface type
// - [x] flaps, gear, slats, aerobrakes, whatever
//     - [ ] local time on hud
//     - [ ] stall horn for the cessna
//     - [ ] g limits
// - [ ] different planes (172, pa-28, cub, otter, citation, 737-200)
//      - [x] load their aero models from tomls
//      - [ ] actual .obj meshes and textures
//      - [ ] do actual engine/prop models, move rpm calc from front-end to engine backend
// - [x] fuel, wet mass, cargo mass
// - [x] waypoints, IFR, ATC call outs? flight plans?
//     - [ ] keep approaches clear of terrain
//     - [ ] small sound effect when a waypoint has been cleared
// - [ ] missions/scenarios
//     - [x] load from toml, title, have desc, region, ToD, plane load out, waypoints, and landing objectives
//     - [ ] use apricot modal instead of Notice, because Notice doens't do word wrapping!
//     - [ ] custom/free-flight mission editor
//     - [ ] scenario shuffle
//     - [ ] start mid-air at lat/lon/alt and velocity (grand canyon J3 run!)
//     - [x] hiker rescue
//     - [ ] multi-leg landing scenarios
//     - [x] specific debrief titles
// - [ ] main menu
//     - [x] main menu should use a blurry rendering of some Sight baked to an HDR as the background
//     - [x] move delta-horizon's UI to apricot and use that (replace notices with modals)
//     - [x] lists scenarios
//     - [ ] arrow keys should select the next scenario down
//     - [ ] estimated time for the scenarios
// - [ ] pause menu (split up sim clock vs app clock)
// - [ ] ability to configure joysticks and key bindings
// - [ ] cockpit camera? idrc about this ngl
// - [ ] ATIS readouts, maybe in a synthesized/phonetic voice? that'd be cool
// - [ ] flight recorder for analysis
// - [ ] career mode, where you have to do contracts for money for upgrades to your plane or for better planes?

fn main() -> Result<(), Error> {
    run(
        AppConfig {
            title: "Flight Sim",
            window_size: I32Vec2::new(1536, 864),
            escape_quits: false,
            ..Default::default()
        },
        |app| Menu::new(app, std::env::args().nth(1)),
    )
}

struct FlightSim {
    light: DirectionalLight,

    water_program: ProgramId,
    sea_mesh: MeshId,
    atmosphere: Atmosphere,
    runway_lights_program: ProgramId,
    star_program: ProgramId,
    star_mesh: MeshId,

    world: World,
    weather: Weather,

    hud: Hud,
    minimap: Minimap,

    plane_mesh: MeshId,
    plane_trim_mesh: MeshId,
    plane_prop_mesh: MeshId,
    cube_mesh: MeshId,
    prop_angle: f64, // [rad]
    prop_rps: f64,   // displayed revolutions per second

    camera: ChaseCamera,

    engine_rpm: f64,
    engine_sound: Option<SynthStream<EngineSound>>,

    plane: Airplane,
    controls: Controls,

    route: Route,

    scenario: Scenario,
    /// Where `scenario` was read from, to read it again on restart
    scenario_path: String,
    /// Grades the whole gosh darn flight
    judge: Option<Judge>,
    /// Time since the scenario started [s]
    clock: f64,
}

impl FlightSim {
    fn new(app: &App, scenario_path: &str, map: Heightmap) -> Result<Self, Error> {
        let renderer = &app.renderer;

        // Replace the default 3d shader with our super cool epic shader
        renderer.add_program_from_source(
            glsl!("shaders/atmosphere.glsl", "shaders/3d.vert"),
            glsl!(
                "shaders/lighting.glsl",
                "shaders/atmosphere.glsl",
                "shaders/tonemap.glsl",
                "shaders/noise.glsl",
                "shaders/terrain.glsl",
                "shaders/3d.frag",
            ),
            Some("3d"),
        )?;
        let sky_program = renderer.add_program_from_source(
            include_str!("shaders/sky.vert"),
            glsl!(
                "shaders/atmosphere.glsl",
                "shaders/sky_lut.glsl",
                "shaders/tonemap.glsl",
                "shaders/sky.frag",
            ),
            Some("sky"),
        )?;
        let water_program = renderer.add_program_from_source(
            glsl!("shaders/atmosphere.glsl", "shaders/3d.vert"),
            glsl!(
                "shaders/atmosphere.glsl",
                "shaders/sky_lut.glsl",
                "shaders/tonemap.glsl",
                "shaders/lighting.glsl",
                "shaders/noise.glsl",
                "shaders/water.frag"
            ),
            Some("water"),
        )?;
        let runway_lights_program = renderer.add_program_from_source(
            glsl!("shaders/atmosphere.glsl", "shaders/runway_lights.vert"),
            glsl!("shaders/tonemap.glsl", "shaders/runway_lights.frag"),
            Some("runway lights"),
        )?;
        let star_program = renderer.add_program_from_source(
            glsl!(
                "shaders/atmosphere.glsl",
                "shaders/sky_lut.glsl",
                "shaders/stars.vert"
            ),
            glsl!("shaders/tonemap.glsl", "shaders/stars.frag"),
            Some("stars"),
        )?;

        // Atmosphere lookups for the shaders
        let atmosphere = Atmosphere::new(renderer)?;
        for program in [
            renderer.builtins.program_3d,
            sky_program,
            water_program,
            runway_lights_program,
            star_program,
        ] {
            atmosphere.connect(renderer, program);
        }

        // The scenario decides where, when, and in what
        let scenario_path = scenario_path.to_string();
        let scenario = Scenario::load(&scenario_path);

        let mut light = DirectionalLight::new(Vec3::y(), 2048)?;
        light.frustum.shadow_distance = 150.0;
        app.renderer.set_light(Some(&light));

        let world = World::new(renderer, map).expect("couldnt build world");

        let plane_model = plane_model::airplane_model();
        let mut sim = Self {
            light,
            plane_mesh: renderer.add_mesh_data(plane_model.body, None),
            plane_trim_mesh: renderer.add_mesh_data(plane_model.trim, None),
            plane_prop_mesh: renderer.add_mesh_data(plane_model.prop, None),
            cube_mesh: renderer.add_mesh_data(MeshData::cube(), None),
            runway_lights_program,
            star_program,
            star_mesh: renderer.add_mesh_data(
                stars::star_mesh("assets/stars.csv").expect("couldn't load the stars"),
                None,
            ),
            atmosphere,
            prop_angle: 0.0,
            prop_rps: 0.0,
            camera: ChaseCamera::new(),
            engine_rpm: 700.0,
            engine_sound: app.audio.start_synth(EngineSound::new()),
            world,
            weather: Weather::new(&scenario.weather),
            hud: Hud::new(&app.renderer)?,
            minimap: Minimap::new(&app.renderer)?,
            water_program,
            sea_mesh: renderer.add_mesh_data(sea_grid(128), None),
            plane: Airplane::new(scenario.plane_config()),
            controls: Controls::new(),
            route: Route::new(vec![]),
            scenario,
            scenario_path,
            judge: None,
            clock: 0.0,
        };

        sim.start(renderer);

        Ok(sim)
    }

    /// Set everything up how the scenario starts. Reads the scenario and plane files again, so
    /// edits show up without relaunching, except the region, which needs a relaunch
    fn start(&mut self, renderer: &RenderContext) {
        const APPROACH_THROTTLE: f32 = 0.4; // keeps a light plane on a 3 degree slope, roughly

        // Fresh scenario, sun, and plane
        let scenario = Scenario::load(&self.scenario_path);
        if scenario.region != self.scenario.region {
            eprintln!("changing to {} needs a relaunch", scenario.region);
        }
        self.scenario = scenario;
        renderer.set_light(Some(&self.light));
        self.plane = Airplane::new(self.scenario.plane_config());
        self.weather = Weather::new(&self.scenario.weather);
        self.plane
            .load(self.scenario.fuel_fraction, &self.scenario.station_loads)
            .unwrap_or_else(|e| panic!("{}: {e}", self.scenario_path));
        self.engine_rpm = 700.0;

        // Place the plane
        let land = self
            .world
            .runway(&self.scenario.land)
            .unwrap_or_else(|| panic!("no runway {}", self.scenario.land));
        let strip = self.world.strip(land);
        let airborne = match &self.scenario.start {
            Start::Runway { runway } => {
                let runway = self
                    .world
                    .runway(runway)
                    .unwrap_or_else(|| panic!("no runway {runway}"));
                let (spot, heading) = self.world.spawn_point(runway);
                self.plane.place(spot + vec3(0.0, 1.5, 0.0), heading);
                self.controls.throttle = 0.0;
                false
            }
            &Start::Final {
                distance_nm,
                height_ft,
                speed_kt,
            } => {
                let spot = strip.threshold - strip.dir * distance_nm * M_PER_NM;
                let (ground, _) = self.world.ground(strip.threshold.x, strip.threshold.y);
                let pos = vec3(spot.x, ground as f64 + height_ft * M_PER_FT, spot.y);

                let runway_dir = vec3(strip.dir.x, 0.0, strip.dir.y);
                let air = self.weather.air_at(pos, ground as f64);
                let wind = air.wind;
                let crosswind = wind - runway_dir * wind.dot(&runway_dir);
                let speed = speed_kt * MS_PER_KT;
                let air_vel = runway_dir
                    * (speed * speed - crosswind.norm_squared()).max(0.0).sqrt()
                    - crosswind; // nose into the crosswind so the ground track stays on the centerline

                self.plane.place(pos, air_vel.x.atan2(-air_vel.z));
                self.plane.vel = air_vel + wind;
                self.controls.throttle = APPROACH_THROTTLE;
                self.plane.trim_level(APPROACH_THROTTLE as f64, air);

                true
            }
        };
        self.camera.reset(&self.plane);

        // Route to the runway, minus fixes already behind an airborne start
        let here = vec2(self.plane.pos.x, self.plane.pos.z);
        let mut sights: Vec<Waypoint> = self
            .scenario
            .sights
            .iter()
            .map(|s| Waypoint {
                name: s.name.clone(),
                pos: self.world.map.geo.to_world(s.lat, s.lon),
                altitude: s.altitude_ft.map(|ft| ft * M_PER_FT),
                kind: WaypointKind::Landmark,
            })
            .collect();
        let tour = Tour::new(
            sights
                .iter()
                .zip(&self.scenario.sights)
                .map(|(w, s)| (w.name.clone(), w.pos, s.radius_m)),
        );

        let mut objectives: Vec<Box<dyn Objective>> = vec![Box::new(tour)];
        if let Some(setup) = &self.scenario.rescue {
            let area = self.world.map.geo.to_world(setup.lat, setup.lon);
            let rescue = Rescue::new(
                setup,
                area,
                &self.plane,
                &self.scenario.land,
                &|x, z| self.world.ground(x, z),
                &self.weather,
                &mut rand::thread_rng(),
            )
            .unwrap_or_else(|e| panic!("{}: {e}", self.scenario_path));

            let spot = rescue.spot();
            let (lat, lon) = self.world.map.geo.to_lat_lon(spot.x, spot.z);
            eprintln!("hikers at {lat:.4}, {lon:.4}");

            objectives.push(Box::new(rescue));
            sights.push(Waypoint {
                name: setup.area.clone(),
                pos: area,
                altitude: None,
                kind: WaypointKind::Landmark,
            })
        }

        // Route to the landing approach
        let out = |p: DVec2| (strip.threshold - p).dot(&strip.dir); // how far out along final [m]
        let joins = sights.last().map(|w| w.pos).or(airborne.then_some(here));
        let approach = self
            .world
            .approach(land)
            .into_iter()
            .filter(|w| joins.is_none_or(|j| out(w.pos) < out(j).max(1.0))); // the threshold itself always stays
        self.route = Route::new(sights.into_iter().chain(approach).collect());

        self.judge = Landing::new(&self.scenario.land, self.world.strips(), airborne)
            .map(|landing| Judge::new(landing, objectives));
        self.clock = 0.0;

        // Ground around the new spot, all at once
        self.world.recenter(self.plane.pos);
        self.world.update(renderer, self.plane.pos, usize::MAX);
    }

    fn unload(&mut self, renderer: &RenderContext) {
        self.world.unload(renderer);
        for mesh in [
            self.plane_mesh,
            self.plane_trim_mesh,
            self.plane_prop_mesh,
            self.cube_mesh,
            self.sea_mesh,
        ] {
            renderer.unload_mesh(mesh);
        }
    }
}

impl Scene for FlightSim {
    fn update(&mut self, app: &App) -> SceneCommand {
        if app.input.key_pressed(Scancode::Escape) {
            self.unload(&app.renderer);
            app.set_cursor_captured(false);
            return SceneCommand::Pop(1);
        }

        if app.input.key_pressed(Scancode::Tab) {
            app.set_cursor_captured(!app.cursor_captured());
        }

        let dt = app.dt.as_secs_f64();

        // Scenario judgements
        if app.input.key_pressed(Scancode::R) {
            self.start(&app.renderer);
        }
        self.clock += dt;
        if let Some(judge) = &mut self.judge {
            judge.update(&mut self.plane, dt);
        }

        let shown_clock = (self.clock / SUN_STEP_SECS).floor() * SUN_STEP_SECS;
        let hours = self.scenario.time_of_day + shown_clock / 3600.0;
        let (latitude, _) = self
            .world
            .map
            .geo
            .to_lat_lon(self.plane.pos.x, self.plane.pos.z);
        let latitude = (latitude * 10.0).round() / 10.0;
        self.light
            .frustum
            .set_direction(sun_direction(latitude, self.scenario.day_of_year, hours));
        let star_hours = self.scenario.time_of_day + self.clock / 3600.0;
        app.renderer
            .uniform(self.star_program, "u_star_rotation")
            .set_mat3(&star_rotation(
                latitude,
                self.scenario.day_of_year,
                star_hours,
            ));

        self.weather.update(dt);

        self.controls.update_input(&app.input, app.dt.as_secs_f32());
        self.plane.update(
            &self.controls,
            app.dt.as_secs_f64(),
            &|x, z| self.world.ground(x, z),
            &|pos| {
                let (ground, _) = self.world.ground(pos.x, pos.z);
                self.weather.air_at(pos, ground as f64)
            },
        );
        self.world.recenter(self.plane.pos);
        self.world
            .update(&app.renderer, self.plane.pos, LOADS_PER_FRAME);
        self.route.update(self.plane.pos);

        // For fixed speed props
        // TODO: Configurable?!
        let running = self.plane.engine_running();
        let power_rpm = if running {
            700.0 + self.controls.throttle as f64 * 1600.0
        } else {
            0.0
        };

        let (ground, _) = self.world.ground(self.plane.pos.x, self.plane.pos.z);
        let airspeed =
            (self.plane.vel - self.weather.wind_at(self.plane.pos, ground as f64)).norm();
        let target_rpm = (power_rpm + airspeed * 6.0).min(2800.0);
        self.engine_rpm += (target_rpm - self.engine_rpm) * (1.5 * dt).min(1.0);

        let (rpm, throttle, airspeed) = (
            self.engine_rpm,
            if running { self.controls.throttle } else { 0.0 },
            airspeed,
        );
        if let Some(sound) = &mut self.engine_sound {
            sound.with(|e| {
                e.rpm = rpm as f32;
                e.throttle = throttle as f32;
                e.airspeed = airspeed as f32;
            });
        }

        // Engine spools up and down rather than snapping
        // TODO: Take this from the engine model, don't do this on the front end!
        self.prop_rps = self.engine_rpm / 2700.0 * 7.5;
        self.prop_angle =
            (self.prop_angle + self.prop_rps * std::f64::consts::TAU * dt) % std::f64::consts::TAU;

        // Chase the plane
        let camera = self.camera.update(
            &app.input,
            app.cursor_captured(),
            &self.plane,
            &self.world.origin,
            dt,
        );
        app.renderer.set_camera(camera);

        SceneCommand::None
    }

    fn render(&mut self, app: &App) {
        let renderer = &app.renderer;

        self.atmosphere.update(
            renderer,
            renderer.camera().position().y,
            self.light.direction(),
        );

        let sea_size = 2.0 * RENDER_DISTANCE as f32;
        let plane_pos = self.world.origin.relative(self.plane.pos);
        let sea: Mat4 = nalgebra_glm::scale(
            &nalgebra_glm::translation(&vec3(plane_pos.x, 0.0, plane_pos.z)),
            &vec3(sea_size, 1.0, sea_size),
        );

        let origin = vec2(
            self.world.origin.pos.x as f32,
            self.world.origin.pos.z as f32,
        );
        for program in [renderer.builtins.program_3d, self.water_program] {
            renderer.uniform(program, "u_origin").set_vec2(&origin);
        }

        self.minimap.render(renderer, &self.plane, &self.world);

        let plane_model = self.plane.model_matrix(&self.world.origin);

        let prop_model = nalgebra_glm::rotate_x(
            &nalgebra_glm::translate(&plane_model, &plane_model::PROP_HUB),
            self.prop_angle as f32,
        );

        let markers = self.judge.as_ref().map(Judge::markers).unwrap_or_default();

        // render the shadows
        renderer.shadow_pass(&mut self.light, |pass| {
            pass.draw(self.plane_mesh, plane_model);
            pass.draw(self.plane_trim_mesh, plane_model);
            pass.draw(self.plane_prop_mesh, prop_model);
            self.world.draw_shadows(pass);
            for m in &markers {
                pass.draw(self.cube_mesh, m.model(&self.world.origin));
            }
        });

        renderer.clear(vec4(0.6, 0.8, 0.95, 1.0));

        self.world.draw(renderer, self.plane.pos);

        for m in &markers {
            renderer.draw_mesh(self.cube_mesh, m.model(&self.world.origin), m.color);
        }

        // Draw the water
        renderer
            .uniform(self.water_program, "u_time")
            .set_f32((app.seconds % 1000.0) as f32);
        renderer.draw_mesh_with_program(
            self.water_program,
            self.sea_mesh,
            sea,
            &DrawOptions::default(),
        );

        // Draw the plane
        renderer.draw_mesh(self.plane_mesh, plane_model, vec4(0.9, 0.9, 0.9, 1.0));
        renderer.draw_mesh(
            self.plane_trim_mesh,
            plane_model,
            vec4(0.2, 0.22, 0.25, 1.0),
        );
        renderer.draw_mesh(self.plane_prop_mesh, prop_model, vec4(0.2, 0.22, 0.25, 1.0));

        // Draw the sky, after everything else 3d
        renderer.draw_sky(self.light.direction());

        // Stars, over the sky
        renderer
            .uniform(self.star_program, "u_screen_height")
            .set_f32(renderer.screen_size().y as f32);
        renderer.draw_mesh_with_program(
            self.star_program,
            self.star_mesh,
            Mat4::identity(),
            &DrawOptions {
                depth_write: false,
                culling: false,
                ..Default::default()
            },
        );

        // Draw the runway lights
        renderer
            .uniform(self.runway_lights_program, "u_screen_height")
            .set_f32(renderer.screen_size().y as f32);
        self.world
            .draw_runway_lights(renderer, self.runway_lights_program, self.plane.pos);

        let data = FlightData::gather(
            &self.plane,
            &self.controls,
            &self.world,
            &self.weather,
            &self.route,
        );
        let notice = match self.judge.as_ref().and_then(Judge::debrief) {
            Some(debrief) => Some(debrief),
            None if self.clock < BRIEFING_TIME => Some(self.scenario.briefing()),
            None => self.judge.as_ref().and_then(Judge::notice),
        };
        self.hud
            .draw(renderer, &data, &self.minimap, app.fps, notice.as_ref());
    }
}

fn sea_grid(cells: u32) -> MeshData {
    let mut mesh = apricot::terrain::mesh_smooth(cells, cells, 1, 0.0, |_, _| 0.0);
    let n = cells as f32;
    for v in &mut mesh.vertices {
        v.position = vec3(v.position.x / n - 0.5, 0.0, v.position.z / n - 0.5);
    }
    mesh
}
