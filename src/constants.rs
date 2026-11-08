// Atmospheric constants
pub const P0: f64 = 101325.0; // Pascal, sea level static pressure
pub const T0: f64 = 288.15; // Kelvin, sea level static temperature
pub const RHO0: f64 = 1.2250; // kg/m^3, sea level density
pub const G0: f64 = 9.80665; // m/s^2, acceleration of gravity
pub const R: f64 = 287.052874; // J/(kg*K), gas constant for air
pub const GAMMA: f64 = 1.4; // heat capacity ratio for air, Cp / Cv = 1.4
pub const A0: f64 = 340.29399; // m/s, speed of sound at sea level (GAMMA*R*T0).sqrt()
pub const SUTHERLAND_CONST: f64 = 110.4; // K, Sutherland's constant for air
pub const T_REF: f64 = 273.15; // K, reference temperature for Sutherland's law
pub const MU_REF: f64 = 1.1716e-5; // Pa*s, reference dynamic viscosity
pub const R_EARTH: f64 = 6_356_766.0; // m, radius of earth per 1976 standard atmosphere