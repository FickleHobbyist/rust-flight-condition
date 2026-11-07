use std::fmt;

// Atmospheric constants
pub const P0: f64 = 101325.0; // Pascal, sea level static pressure
pub const T0: f64 = 288.15; // Kelvin, sea level static temperature
pub const RHO0: f64 = 1.2250; // kg/m^3, sea level density
pub const G0: f64 = 9.80665; // m/s^2, acceleration of gravity
pub const R: f64 = 287.052874; // J/(kg*K), gas constant for air
pub const GAMMA: f64 = 1.4; // heat capacity ratio for air, Cp / Cv = 1.4
pub const SUTHERLAND_CONST: f64 = 110.4; // K, Sutherland's constant for air
pub const T_REF: f64 = 273.15; // K, reference temperature for Sutherland's law
pub const MU_REF: f64 = 1.1716e-5; // Pa*s, reference dynamic viscosity

const H_BASE: [f64; 8] = [0.0, 11000.0, 20000.0, 32000.0, 47000.0, 51000.0, 71000.0, 84852.0];
const PAMB_BASE: [f64; 8] = [P0, 22632.1, 5474.89, 868.019, 110.906, 66.9389, 3.95642, f64::NAN];
const TAMB_BASE: [f64; 8] = [T0, 216.65, 216.65, 228.65, 270.65, 270.65, 214.65, 186.946];
const T_LAPSE: [f64; 8] = [-0.0065, 0.0, 0.001, 0.0028, 0.0, -0.0028, -0.002, f64::NAN];

#[derive(Debug)]
pub struct Atmos {
    pub Pamb:   Vec<f64>, // ambient (static) pressure
    pub Tamb:   Vec<f64>, // ambient (static) temperature
    pub rho:    Vec<f64>, // density
    pub a:      Vec<f64>, // speed of sound
    pub mu:     Vec<f64>, // dynamic viscosity
    pub nu:     Vec<f64>, // kinematic viscosity
}
impl Default for Atmos {
    fn default() -> Self {
        Self {
            Pamb: vec![P0],
            Tamb: vec![T0],
            rho:  vec![RHO0],
            a:  Default::default(),
            mu: Default::default(),
            nu: Default::default(),
        }
    }
}
impl fmt::Display for Atmos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Pamb={:?}", self.Pamb).ok();
        writeln!(f, "Tamb={:?}", self.Tamb).ok();
        writeln!(f, "rho={:?}", self.rho).ok();
        writeln!(f, "a={:?}", self.a).ok();
        writeln!(f, "mu={:?}", self.mu).ok();
        writeln!(f, "nu={:?}", self.nu)
    }
}
impl Atmos {
    pub fn new(h_geopotential: &[f64]) -> Self {
        let mut obj: Atmos = Self {
            ..Default::default()
        };
        obj.update(h_geopotential);
        return obj
    }
    pub fn update(self: &mut Self, h_geopotential: &[f64]) {
        let n = h_geopotential.len();

        // preallocate all fields
        self.Pamb = Vec::with_capacity(n);
        self.Tamb = Vec::with_capacity(n);
        self.rho = Vec::with_capacity(n);
        self.a = Vec::with_capacity(n);
        self.mu = Vec::with_capacity(n);
        self.nu = Vec::with_capacity(n);

        for &h in h_geopotential {
            let i_base = (0..7)
                .find(|&i| h < H_BASE[i+1])
                .unwrap_or(6);

            let dh = h - H_BASE[i_base];
            let t_lapse = T_LAPSE[i_base];

            let Tamb = TAMB_BASE[i_base] +  t_lapse * dh;

            let Pamb = if t_lapse.abs() < 1e-12 {
                // isothermal layer
                PAMB_BASE[i_base] * (-(G0*dh) / (R*TAMB_BASE[i_base])).exp()
            } else {
                // non-isothermal layer
                PAMB_BASE[i_base] * (TAMB_BASE[i_base]/Tamb).powf(G0/(R*t_lapse))
            };

            let rho = Pamb / (R*Tamb);

            let a = (GAMMA * R * Tamb).sqrt();
            
            let mu = (MU_REF)*((Tamb/T_REF).powf(3.0/2.0))*((T_REF + SUTHERLAND_CONST)/(Tamb+SUTHERLAND_CONST));

            let nu = mu / rho;

            self.Tamb.push(Tamb);
            self.Pamb.push(Pamb);
            self.rho.push(rho);
            self.a.push(a);
            self.mu.push(mu);
            self.nu.push(nu);
        }
    }
    // pub fn in_imperial(&self) {
    //     // TODO
    // }
}