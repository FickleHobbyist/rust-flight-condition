#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

use std::num::FpCategory::Infinite;

use ninterp::{num_traits::Pow, strategy::utils::locate_axis};

// Atmospheric constants
pub const P0: f64 = 101325.0; // Pascal, sea level static pressure
pub const T0: f64 = 288.15; // Kelvin, sea level static temperature
pub const rho0: f64 = 1.2250; // kg/m^3, sea level density
pub const g: f64 = 9.80665; // m/s^2, acceleration of gravity
pub const R: f64 = 287.052874; // J/(kg*K), gas constant for air
pub const gamma: f64 = 1.4; // heat capacity ratio for air, Cp / Cv = 1.4
pub const C: f64 = 110.4; // K, Sutherland's constant for air

const H_GEO_BASE: [f64; 8] = [0.0, 11000.0, 20000.0, 32000.0, 47000.0, 51000.0, 71000.0, 84852.0];
const PAMB_BASE: [f64; 8] = [P0, 22632.1, 5474.89, 868.019, 110.906, 66.9389, 3.95642, f64::NAN];
const TAMB_BASE: [f64; 8] = [T0, 216.65, 216.65, 228.65, 270.65, 270.65, 214.65, 186.946];
const T_LAPSE_LAYER: [f64; 8] = [-0.0065, 0.0, 0.001, 0.0028, 0.0, -0.0028, -0.002, f64::NAN];

#[derive(Debug)]
pub struct Altitude {
    Geopotential: f64,
    Geometric: f64,
    Pressure: f64,
    Density: f64,
    Ground: f64,
}
impl Default for Altitude {
    fn default() -> Self {
        Self {
            Geopotential: Default::default(),
            Geometric: Default::default(),
            Pressure: Default::default(),
            Density: Default::default(),
            Ground: f64::NEG_INFINITY,
        }
    }
}

#[derive(Default)]
pub struct Position {
    Altitude: Altitude,
    Latitude: f64,
    Longitude: f64,
}

// #[derive(Default)]
pub struct Atmos <'altref> {
    Pamb: f64, // ambient (static) pressure
    Tamb: f64, // ambient (static) temperature
    // rho: f64, // density
    // a: f64, // speed of sound
    // mu: f64, // dynamic viscosity
    // nu: f64, // kinematic viscosity
    altitude_: &'altref Altitude,
}
// impl Default for Atmos {

// }
impl Atmos {
    fn new(alt: &Altitude) -> Self {
        Self{
            Pamb: P0,
            Tamb: T0,
            altitude_: alt,
        }
    }
}

#[derive(Default)]
pub enum SpeedType {
    KTAS,
    KIAS,
    KCAS, #[default]
    KEAS,
    Mach,
}

#[derive(Default)]
pub struct Speed<'a> {
    speed_type: SpeedType,
    KTAS: f64, // true airspeed, knots
    KIAS: f64, // indicated airspeed, knots
    KCAS: f64, // calibrated airspeed, knots
    KEAS: f64, // equivalent airspeed, knots
    Vtas: f64, // true airspeed, ft/s
    Vias: f64, // indicated airspeed, ft/s
    Vcas: f64, // calibrated airspeed, ft/s
    Veas: f64, // equivalent airspeed, ft/s
    Mach: f64, // Mach number
    Pt: f64, // total pressure
    Tt: f64, // total temperature
    q: f64, // dynamic pressure
    qc: f64, // compressible dynamic pressure
    atmos_: &'a Atmos,
}

// pub struct FlightCondition<'a, 'b> {
//     Position: Position,
//     Speed: &'a Speed,
//     Atmos: &'b Atmos,
// }
// impl FlightCondition {
//     fn new() -> Self {

//     }
// }
