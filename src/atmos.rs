use std::{fmt, iter::zip};
use crate::constants::*;

// See the following PDF for source data: https://ntrs.nasa.gov/api/citations/19770003812/downloads/19770003812.pdf
// These constants correspond to Model I, with the final layer pressure and lapse rate behavior from Model II.


pub const H_BASE: [f64; 8] = [0.0, 11000.0, 20000.0, 32000.0, 47000.0, 51000.0, 71000.0, 84852.0]; // m
pub const PAMB_BASE: [f64; 8] = [P0, 22632.1, 5474.89, 868.019, 110.906, 66.9389, 3.95642, 0.373384]; // Pascals
pub const TAMB_BASE: [f64; 8] = [T0, 216.65, 216.65, 228.65, 270.65, 270.65, 214.65, 186.946]; // Kelvin
pub const T_LAPSE: [f64; 8] = [-0.0065, 0.0, 0.0010, 0.0028, 0.0, -0.0028, -0.0020, 0.0]; // K/m

#[derive(Debug)]
pub struct Atmos {
    pub Pamb:   Vec<f64>, // ambient (static) pressure
    pub Tamb:   Vec<f64>, // ambient (static) temperature
    pub rho:    Vec<f64>, // density
    pub a:      Vec<f64>, // speed of sound
    pub mu:     Vec<f64>, // dynamic viscosity
    pub nu:     Vec<f64>, // kinematic viscosity
    pub dT_ISA: Vec<f64>, // temperature increment from standard day
}
impl Default for Atmos {
    fn default() -> Self {
        Self {
            Pamb: vec![P0],
            Tamb: vec![T0],
            rho:  vec![RHO0],
            a:  vec![A0],
            mu: Default::default(),
            nu: Default::default(),
            dT_ISA: Default::default(),
        }
    }
}
impl fmt::Display for Atmos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Pamb: {:?}", self.Pamb).ok();
        writeln!(f, "Tamb: {:?}", self.Tamb).ok();
        writeln!(f, "rho: {:?}", self.rho).ok();
        writeln!(f, "a: {:?}", self.a).ok();
        writeln!(f, "mu: {:?}", self.mu).ok();
        writeln!(f, "nu: {:?}", self.nu).ok();
        writeln!(f, "dT_ISA: {:?}", self.dT_ISA)
    }
}
impl Atmos {
    pub fn new() -> Self {
        let mut obj: Atmos = Self {
            ..Default::default()
        };
        obj.update(&[0.0], &[0.0]);
        return obj
    }
    pub fn update(self: &mut Self, h_geopotential: &[f64], dT_ISA: &[f64]) {
        let n = h_geopotential.len();

        self.dT_ISA = dT_ISA.to_vec();

        // preallocate all fields
        self.Pamb = Vec::with_capacity(n);
        self.Tamb = Vec::with_capacity(n);
        self.rho = Vec::with_capacity(n);
        self.a = Vec::with_capacity(n);
        self.mu = Vec::with_capacity(n);
        self.nu = Vec::with_capacity(n);

        for (&h, &dT) in zip(h_geopotential, dT_ISA) {

            let i_base: usize = H_BASE.partition_point(|&hb| h > hb).max(1) - 1;
            
            let hb: f64 = H_BASE[i_base];
            let pb: f64 = PAMB_BASE[i_base];
            let dh: f64 = h - H_BASE[i_base];
            let t_lapse: f64 = T_LAPSE[i_base];
            
            // apply this temperature offset to base layer temperatures
            let tb: f64 = TAMB_BASE[i_base]+dT;

            // println!("h: {h}, i_base: {i_base}, h_base: {hb}, t_lapse: {t_lapse}, p_base: {pb}, t_base: {tb}");

            let Tamb: f64 = tb +  t_lapse * dh;

            let Pamb: f64 = if t_lapse.abs() < 1e-12 {
                // isothermal layer
                pb * (-(G0*dh) / (R*tb)).exp()
            } else {
                // non-isothermal layer
                pb * (tb/Tamb).powf(G0/(R*t_lapse))
            };

            let rho: f64 = Pamb / (R*Tamb);

            let a: f64 = (GAMMA * R * Tamb).sqrt();
            
            // This equation does not seem to evaluate to the expected result. Checked in Python and got expected value. What's wrong?
            let mu: f64 = MU_REF * ( (Tamb/T_REF).powf(1.5) ) * ( (T_REF + SUTHERLAND_CONST)/(Tamb + SUTHERLAND_CONST) );

            let nu: f64 = mu / rho;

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