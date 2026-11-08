use std::{fmt, iter::zip};
use crate::constants::*;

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
        writeln!(f, "Pamb={:?}", self.Pamb).ok();
        writeln!(f, "Tamb={:?}", self.Tamb).ok();
        writeln!(f, "rho={:?}", self.rho).ok();
        writeln!(f, "a={:?}", self.a).ok();
        writeln!(f, "mu={:?}", self.mu).ok();
        writeln!(f, "nu={:?}", self.nu)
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
            let i_base = (0..7)
                .find(|&i| h < H_BASE[i+1])
                .unwrap_or(6);

            let dh = h - H_BASE[i_base];
            let t_lapse = T_LAPSE[i_base];
            
            // apply this temperature offset to base layer temperatures
            let tb: Vec<f64> = TAMB_BASE.into_iter().map(|t| {t+dT}).collect();

            let Tamb = tb[i_base] +  t_lapse * dh;

            let Pamb = if t_lapse.abs() < 1e-12 {
                // isothermal layer
                PAMB_BASE[i_base] * (-(G0*dh) / (R*tb[i_base])).exp()
            } else {
                // non-isothermal layer
                PAMB_BASE[i_base] * (tb[i_base]/Tamb).powf(G0/(R*t_lapse))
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