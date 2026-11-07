use std::cell::RefCell;
use std::iter::zip;
use std::rc::{Rc, Weak};

use crate::atmos::*;
use crate::flight_condition::FlightCondition;

#[derive(Default)]
pub enum SpeedType {
    KTAS,
    KIAS,
    KCAS, #[default]
    KEAS,
    Mach,
}

pub struct Speed {
    speed_type: SpeedType,
    KTAS:   Vec<f64>, // true airspeed, knots
    KIAS:   Vec<f64>, // indicated airspeed, knots
    KCAS:   Vec<f64>, // calibrated airspeed, knots
    KEAS:   Vec<f64>, // equivalent airspeed, knots
    Vtas:   Vec<f64>, // true airspeed, ft/s
    Vias:   Vec<f64>, // indicated airspeed, ft/s
    Vcas:   Vec<f64>, // calibrated airspeed, ft/s
    Veas:   Vec<f64>, // equivalent airspeed, ft/s
    Mach:   Vec<f64>, // Mach number
    Pt:     Vec<f64>, // total pressure
    Tt:     Vec<f64>, // total temperature
    q:      Vec<f64>, // dynamic pressure
    qc:     Vec<f64>, // compressible dynamic pressure
    parent: Option<Weak<RefCell<FlightCondition>>>
}
impl Speed {
    pub fn new() -> Self {
        Self {
            speed_type: SpeedType::KCAS,
            KTAS: vec![0.0],
            KIAS: vec![0.0],
            KCAS: vec![0.0],
            KEAS: vec![0.0],
            Vtas: vec![0.0],
            Vias: vec![0.0],
            Vcas: vec![0.0],
            Veas: vec![0.0],
            Mach: vec![0.0],
            Pt: vec![P0],
            Tt: vec![T0],
            q: vec![0.0],
            qc: vec![0.0],
            parent: None,
        }
    }
    pub fn set_parent(self: &mut Self, parent: Option<Weak<RefCell<FlightCondition>>>) {
        self.parent = parent;
    }

    pub fn set_KIAS(self: &mut Self, atmos: &Atmos) {
        // TODO
    }
    pub fn set_KCAS(self: &mut Self, atmos: &Atmos) {
        // TODO
    }
    pub fn set_KEAS(self: &mut Self, atmos: &Atmos) {
        // TODO
    }
    pub fn set_KTAS(self: &mut Self, atmos: &Atmos) {
        // TODO
    }
}

pub fn calc_qc(Pamb: &[f64], Mach: &[f64]) -> Vec<f64> {
    let nP = Pamb.len();
    let nM = Mach.len();
    assert!(nP == nM, "Pamb and Mach must have same length");
    let mut qc: Vec<f64> = Vec::with_capacity(nM);

    for (P, M) in zip(Pamb, Mach) {
        qc.push(
            P * ( (1.0 + 0.2*M.powi(2)).powf(7.0/2.0) - 1.0 )
        )
    }
    return qc
}

pub fn tas_to_eas(rho:  &[f64], vtas: &[f64]) -> Vec<f64> {
    assert!(rho.len() == vtas.len(), "Inputs must have same length");
    let mut tas: Vec<f64> = Vec::with_capacity(vtas.len());
    for (rho_, vtas_) in zip(rho, vtas) {
        tas.push(vtas_*(rho_/RHO0).sqrt());
    }
    return tas
}

pub fn tas_to_mach(vtas: &[f64], speed_of_sound: &[f64]) -> Vec<f64> {
    assert!(speed_of_sound.len() == vtas.len(), "Inputs must have same length");
    let mut mach: Vec<f64> = Vec::with_capacity(vtas.len());
    for (vtas_, a) in zip(vtas, speed_of_sound) {
        mach.push(vtas_/a);
    }
    return mach
}


