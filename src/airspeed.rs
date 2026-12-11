use std::{fmt, iter::zip};
use crate::constants::*;
use crate::atmos::*;

#[derive(Default, Debug)]
pub enum SpeedType {
    TAS,
    IAS,
    CAS, #[default]
    EAS,
    Mach,
}

#[derive(Debug)]
pub struct Speed {
    speed_type: SpeedType,
    Vtas:   Vec<f64>, // true airspeed, m/s
    Vias:   Vec<f64>, // indicated airspeed, m/s
    Vcas:   Vec<f64>, // calibrated airspeed, m/s
    Veas:   Vec<f64>, // equivalent airspeed, m/s
    Mach:   Vec<f64>, // Mach number
    Pt:     Vec<f64>, // total pressure
    Tt:     Vec<f64>, // total temperature
    q:      Vec<f64>, // dynamic pressure
    qc:     Vec<f64>, // compressible dynamic pressure
    Re_L:   Vec<f64>, // Reynolds number per foot, 1/ft
}
impl Default for Speed {
    fn default() -> Self {
        Self {
            speed_type: SpeedType::CAS,
            Vtas: vec![0.0],
            Vias: vec![0.0],
            Vcas: vec![0.0],
            Veas: vec![0.0],
            Mach: vec![0.0],
            Pt: vec![P0],
            Tt: vec![T0],
            q:  vec![0.0],
            qc: vec![0.0],
            Re_L: vec![0.0],
        }
    }
}
impl fmt::Display for Speed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "speed_type: {:?}", self.speed_type).ok();
        writeln!(f, "Vtas: {:?}", self.Vtas).ok();
        writeln!(f, "Vias: {:?}", self.Vias).ok();
        writeln!(f, "Vcas: {:?}", self.Vcas).ok();
        writeln!(f, "Veas: {:?}", self.Veas).ok();
        writeln!(f, "Mach: {:?}", self.Mach).ok();
        writeln!(f, "Pt: {:?}", self.Pt).ok();
        writeln!(f, "Tt: {:?}", self.Tt).ok();
        writeln!(f, "q: {:?}", self.q).ok();
        writeln!(f, "qc: {:?}", self.qc).ok();
        writeln!(f, "Re_L: {:?}", self.Re_L)
    }
}
impl Speed {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
    pub fn set_IAS(self: &mut Self, atmos: &Atmos, val: &[f64]) {
        todo!()
    }
    pub fn set_CAS(self: &mut Self, atmos: &Atmos, val: &[f64]) {
        todo!()
    }
    pub fn set_EAS(self: &mut Self, atmos: &Atmos, val: &[f64]) {
        todo!()
    }
    pub fn set_TAS(self: &mut Self, atmos: &Atmos, vtas: &[f64]) {
        // Extract necessary fields from atmos
        let rho = &atmos.rho;
        let a = &atmos.a;
        let Pamb = &atmos.Pamb;
        let Tamb = &atmos.Tamb;
        let mu = &atmos.mu;
        // Set TAS
        self.Vtas = vtas.to_vec();
        // Update Mach
        self.Mach = tas_to_mach(vtas, a);
        // Update EAS
        self.Veas = tas_to_eas(rho, vtas);
        // Update q
        self.q = tas_to_q(rho, vtas);
        // Update qc
        self.qc = mach_to_qc(Pamb, &self.Mach);
        // Update CAS
        self.Vcas = qc_to_cas(&self.qc);
        // Update IAS
        // TODO: Implement instrumentation error. For now, IAS = CAS
        self.Vias = self.Vcas.clone();
        // Update Pt
        self.Pt = qc_to_pt(Pamb, &self.qc);
        // Update Tt
        self.Tt = mach_to_tt(Tamb, &self.Mach);
        // Update Re_L
        self.Re_L = re_per_L(rho, vtas, mu);

    }
    pub fn set_Mach(self: &mut Self, atmos: &Atmos, val: &[f64]) {
        todo!()
    }
}

pub fn qc_to_pt(Pamb: &[f64], qc: &[f64]) -> Vec<f64> {
    let mut pt = Vec::with_capacity(qc.len());
    for (pamb_, qc_) in zip(Pamb, qc) {
        pt.push(pamb_ + qc_);
    }
    return pt
}

pub fn tas_to_q(rho:  &[f64], vtas: &[f64]) -> Vec<f64> {
    let mut q = Vec::with_capacity(vtas.len());
    for (vtas_, rho_) in zip(vtas, rho) {
        q.push(0.5*rho_*vtas_.powi(2));
    }
    return q
}

pub fn eas_to_q(veas: &[f64]) -> Vec<f64> {
    let mut q = Vec::with_capacity(veas.len());
    for veas_ in veas {
        q.push(0.5*RHO0*veas_.powi(2));
    }
    return q
}

pub fn mach_to_tt(Tamb: &[f64], mach: &[f64]) -> Vec<f64> {
    let mut tt = Vec::with_capacity(mach.len());
    for (Ta,M) in zip(Tamb, mach) {
        let t_tt = (1.0 + ((GAMMA-1.0)/2.0)*M.powi(2)).powi(-1);
        tt.push(Ta/t_tt);
    }
    return tt
}

pub fn mach_to_qc(Pamb: &[f64], mach: &[f64]) -> Vec<f64> {
    let nP = Pamb.len();
    let nM = mach.len();
    assert!(nP == nM, "Pamb and Mach must have same length");
    let mut qc: Vec<f64> = Vec::with_capacity(nM);
    for (Pa, M) in zip(Pamb, mach) {
        qc.push(
            Pa * ( (1.0 + 0.2*M.powi(2)).powf(7.0/2.0) - 1.0 )
        )
    }
    return qc
}

pub fn qc_to_cas(qc: &[f64]) -> Vec<f64> {
    let mut cas: Vec<f64> = Vec::with_capacity(qc.len());
    for qc_ in qc {
        cas.push(A0 * (5.0*( (qc_/P0+1.0).powf(2.0/7.0) - 1.0 )).sqrt());
    }
    return cas
}

pub fn tas_to_eas(rho:  &[f64], vtas: &[f64]) -> Vec<f64> {
    assert!(rho.len() == vtas.len(), "Inputs must have same length");
    let mut tas: Vec<f64> = Vec::with_capacity(vtas.len());
    for (rho_, vtas_) in zip(rho, vtas) {
        tas.push(vtas_*(rho_/RHO0).sqrt());
    }
    return tas
}

pub fn eas_to_tas(rho:  &[f64], veas: &[f64]) -> Vec<f64> {
    assert!(rho.len() == veas.len(), "Inputs must have same length");
    let mut eas: Vec<f64> = Vec::with_capacity(veas.len());
    for (rho_, veas_) in zip(rho, veas) {
        eas.push(veas_/(rho_/RHO0).sqrt());
    }
    return eas
}

pub fn tas_to_mach(vtas: &[f64], speed_of_sound: &[f64]) -> Vec<f64> {
    assert!(speed_of_sound.len() == vtas.len(), "Inputs must have same length");

    // 3 different loop structures for the same result?

    // let mut mach: Vec<f64> = Vec::with_capacity(vtas.len());
    // for (vtas_, a) in zip(vtas, speed_of_sound) {
    //     mach.push(vtas_/a);
    // }

    // let mut mach = vec![0.0f64; vtas.len()];
    // for ((&v, &a), m) in vtas.iter()
    //     .zip(speed_of_sound.iter())
    //     .zip(mach.iter_mut()) {
    //         *m = v / a;
    // }

    let mach: Vec<f64> = vtas
        .into_iter()
        .zip(speed_of_sound)
        .map(|( v,a)| v/a)
        .collect();
    
    return mach
}

pub fn mach_to_tas(mach: &[f64], speed_of_sound: &[f64]) -> Vec<f64> {
    assert!(speed_of_sound.len() == mach.len(), "Inputs must have same length");
    let mut tas: Vec<f64> = Vec::with_capacity(mach.len());
    for (mach, a) in zip(mach, speed_of_sound) {
        tas.push(mach*a);
    }
    return tas
}

pub fn re_per_L(rho: &[f64], vtas: &[f64], mu: &[f64]) -> Vec<f64> {
    assert!(rho.len() == vtas.len() && rho.len() == mu.len(), "Inputs must have same length");
    let mut re: Vec<f64> = Vec::with_capacity(vtas.len());
    for ((rho_, vtas_), mu_) in zip(rho, vtas).zip(mu) {
        re.push(rho_*vtas_/mu_);
    }
    return re
}