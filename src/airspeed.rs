use std::fmt;
use itertools::Itertools;
use itertools::izip;
use crate::constants::*;
use crate::atmos::*;
use crate::utils::*;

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
    pub speed_type: SpeedType,
    pub Vtas:   Vec<f64>, // true airspeed, m/s
    pub Vias:   Vec<f64>, // indicated airspeed, m/s
    pub Vcas:   Vec<f64>, // calibrated airspeed, m/s
    pub Veas:   Vec<f64>, // equivalent airspeed, m/s
    pub Mach:   Vec<f64>, // Mach number
    pub Pt:     Vec<f64>, // total pressure
    pub Tt:     Vec<f64>, // total temperature
    pub q:      Vec<f64>, // dynamic pressure
    pub qc:     Vec<f64>, // compressible dynamic pressure
    pub Re_L:   Vec<f64>, // Reynolds number per foot, 1/ft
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
    pub fn set_CAS(self: &mut Self, atmos: &Atmos, vcas: &[f64]) {
        // TODO: Update more explicitly instead of calling set_TAS which converts back to CAS and generates error.
        let vtas = cas_to_tas(vcas, &atmos.Pamb, &atmos.rho, &atmos.a);
        self.set_TAS(atmos, vtas.as_slice());
    }
    pub fn set_EAS(self: &mut Self, atmos: &Atmos, veas: &[f64]) {
        // TODO: Update more explicitly instead of calling set_TAS which converts back to EAS and generates error.
        let vtas = eas_to_tas(&atmos.rho, veas);
        self.set_TAS(atmos, vtas.as_slice());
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
        self.qc = tas_to_qc(vtas, rho, Pamb, a);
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
    pub fn set_Mach(self: &mut Self, atmos: &Atmos, mach: &[f64]) {
        self.set_TAS(atmos, mach_to_tas(mach, &atmos.a).as_slice());
    }
}

pub fn qc_to_pt(Pamb: &[f64], qc: &[f64]) -> Vec<f64> {
    assert_eq_len!(Pamb, qc);

    izip!(Pamb, qc)
    .map(|(Pamb, qc)| {
        Pamb + qc
    })
    .collect()
}

pub fn qc_to_mach(qc: &[f64], Pamb: &[f64]) -> Vec<f64> {
    assert_eq_len!(qc, Pamb);

    izip!(qc, Pamb)
    .map(|(qc, Pamb)| {
        let mut M = (5.0*( (qc/Pamb+1.0).powf((GAMMA-1.0)/GAMMA) - 1.0 )).sqrt();
        if M >= 1.0 {
            // fixed point iteration to converge on Mach
            let mut dM = f64::INFINITY;
            // let mut i = 0;
            while dM.abs() > 1e-4 {
                // Eq. 3.26, NASA Ref Pub 1046 solved for M
                let M_next = (( (2.0*qc+2.0*Pamb)*((4.0*M.powi(2)-2.0)*GAMMA+2.0).powf(1.0/(GAMMA-1.0)) ) /
                    (Pamb*(GAMMA+1.0).powf((GAMMA+1.0)/(GAMMA-1.0)))).powf((GAMMA-1.0)/(2.0*GAMMA));
                dM = M_next - M;
                // println!("qc_to_mach:: i: {i}, M: {M}, M_next: {M_next}, dM: {dM}");
                // i += 1;
                M = M_next;
            }
        }
        M
    })
    .collect()
}

pub fn qc_to_cas(qc: &[f64]) -> Vec<f64> {
    qc.iter().map(|qc| {
        let mut vcas = A0 * (5.0*( (qc/P0+1.0).powf((GAMMA-1.0)/GAMMA) - 1.0 )).sqrt();
        if vcas >= A0 {
            let mut err = f64::INFINITY;
            let mut step = 0.0;
            let mut vcas_cur = vcas.to_owned();
            let mut qc_cur;
            let mut d_qc_d_v;
            let mut i = 0;
            while err.abs() > 1e-3 {
                qc_cur = cas_to_qc_supersonic(&vcas);
                d_qc_d_v = d_qc_d_vcas_supersonic(&vcas);
                err = qc - qc_cur;
                step = err / d_qc_d_v;
                vcas += step;
                i += 1;
            }
        }
        vcas
    })
    .collect()
}

pub fn tas_to_q(rho:  &[f64], vtas: &[f64]) -> Vec<f64> {
    assert_eq_len!(rho, vtas);

    izip!(rho, vtas)
    .map(|(rho, vtas)|{
        0.5*rho*vtas.powi(2)
    })
    .collect()
}

pub fn tas_to_qc(vtas: &[f64], rho: &[f64], Pamb: &[f64], a: &[f64]) -> Vec<f64> {
    assert_eq_len!(vtas, rho, Pamb);
    
    izip!(vtas,rho,Pamb,a)
    .map(|(vtas,rho,Pamb,a)| {
        if vtas < a {
            tas_to_qc_subsonic(vtas, Pamb, rho)
        } else {
            tas_to_qc_supersonic(vtas, Pamb, rho, a)
        }
    })
    .collect()
}

pub fn tas_to_mach(vtas: &[f64], a: &[f64]) -> Vec<f64> {
    assert_eq_len!(vtas, a);
    izip!(vtas, a)
    .map(|(v, a)| {
        v/a
    })
    .collect()
}

pub fn tas_to_eas(rho:  &[f64], vtas: &[f64]) -> Vec<f64> {
    assert_eq_len!(rho, vtas);

    izip!(rho, vtas)
    .map(|(rho, vtas)| {
        vtas*(rho/RHO0).sqrt()
    })
    .collect()
}

pub fn eas_to_q(veas: &[f64]) -> Vec<f64> {
    veas.iter().map(|veas| {
        0.5*RHO0*veas.powi(2)
    })
    .collect()
}

pub fn eas_to_tas(rho:  &[f64], veas: &[f64]) -> Vec<f64> {
    assert_eq_len!(rho, veas);

    izip!(rho, veas)
    .map(|(rho, veas)| {
        veas/(rho/RHO0).sqrt()
    })
    .collect()
}

pub fn mach_to_tt(Tamb: &[f64], mach: &[f64]) -> Vec<f64> {
    assert_eq_len!(Tamb, mach);

    izip!(Tamb, mach)
    .map(|(Ta, M)| {
        let t_tt = (1.0 + ((GAMMA-1.0)/2.0)*M.powi(2)).powi(-1);
        Ta/t_tt
    })
    .collect()
}

pub fn mach_to_qc(mach: &[f64], Pamb: &[f64], a: &[f64]) -> Vec<f64> {
    assert_eq_len!(mach, Pamb, a);
    izip!(mach, Pamb, a)
    .map(|(M, Pa, a)| {
        if M < a {
            Pa * ( (1.0 + ((GAMMA-1.0)/2.0)*M.powi(2)).powf(GAMMA/(GAMMA-1.0)) - 1.0 )
        } else {
            Pa * (
                ((1.0 + GAMMA)/2.0)*M.powi(2) * (
                    ((1.0+GAMMA).powi(2)*M.powi(2)) /
                    (4.0*GAMMA*M.powi(2) - 2.0*(GAMMA-1.0))
                ).powf(1.0/(GAMMA-1.0)) 
                - 1.0
            )
        }
    })
    .collect()
}

pub fn mach_to_tas(mach: &[f64], a: &[f64]) -> Vec<f64> {
    assert_eq_len!(mach, a);
    
    izip!(mach, a)
    .map(|(m,a)| {
        m*a
    })
    .collect()
}

pub fn cas_to_qc(vcas: &[f64]) -> Vec<f64> {
    vcas.iter().map(|vcas| {
        if vcas < &A0 {
            cas_to_qc_subsonic(vcas)
        } else {
            cas_to_qc_supersonic(vcas)
        }
    })
    .collect()
}

pub fn cas_to_tas(vcas: &[f64], Pamb: &[f64], rho: &[f64], a: &[f64]) -> Vec<f64> {
    let qc_tgt = cas_to_qc(vcas);
    let mut vtas = vcas.to_vec(); // initial guess, exact solution at sea level standard conditions
    let mut err = vec![f64::INFINITY; vcas.len()];
    let mut step = vec![0.0; vcas.len()];
    let tol = 1.0e-6;
    let mut i = 0;
    while err.iter().any(|x| x.abs() > tol) {
        // mask values to operate on (those with err above tol)
        for (vtas, Pamb, rho, a, qc_tgt, err, step) in izip!(&mut vtas, Pamb, rho, a, &qc_tgt, &mut err, &mut step) {
            if err.abs() > tol {
                let vtas_cur = vtas.to_owned();
                let qc;
                let d_qc_d_v;
                if &vtas_cur < a {
                    qc = tas_to_qc_subsonic(&vtas_cur, Pamb, rho);
                    d_qc_d_v = d_qc_d_vtas_subsonic(&vtas_cur, Pamb, rho);
                } else {
                    qc = tas_to_qc_supersonic(&vtas_cur, Pamb, rho, a);
                    d_qc_d_v = d_qc_d_vtas_supersonic(&vtas_cur, Pamb, rho, a);
                }
                *err = (qc_tgt - qc);
                *step = *err / d_qc_d_v;
                *vtas += *step;
            }
        }
        let max_err = err.iter().map(|x: &f64| x.abs()).max_by(|a, b| a.total_cmp(b)).unwrap();
        i += 1;
    }

    vtas
}

pub fn re_per_L(rho: &[f64], vtas: &[f64], mu: &[f64]) -> Vec<f64> {
    assert_eq_len!(rho, vtas, mu);

    izip!(rho, vtas, mu)
    .map(|(rho, vtas, mu)| {
        rho*vtas/mu
    })
    .collect()
}


/// Computes impact pressure from calibrated airspeed (subsonic) for scalar values of CAS, Pamb, and rho
pub fn cas_to_qc_subsonic(vcas: &f64) -> f64 {
    P0 * ( (1.0 + ((GAMMA-1.0)/(2.0*GAMMA))*(RHO0/P0)*vcas.powi(2)).powf(GAMMA/(GAMMA-1.0)) - 1.0)
}
/// Computes impact pressure from calibrated airspeed (supersonic) for scalar values of CAS, Pamb, and rho
pub fn cas_to_qc_supersonic(vcas: &f64) -> f64 {
    ((1.0 + GAMMA)/2.0) * (vcas/A0).powi(2) * P0 * (
        (GAMMA+1.0).powi(2) /
        (4.0*GAMMA - 2.0*(GAMMA-1.0)*(A0/vcas).powi(2))
    ).powf(1.0/(GAMMA-1.0))
    - P0
}

pub fn d_qc_d_vcas_supersonic(vcas: &f64) -> f64 {
    (vcas*P0*(GAMMA+1.0).powf(2.0/(GAMMA-1.0)+1.0))/(A0.powi(2)*(4.0*GAMMA-(2.0*A0.powi(2)*(GAMMA-1.0))/vcas.powi(2)).powf(1.0/(GAMMA-1.0)))-
    (2.0*P0*(GAMMA+1.0).powf(2.0/(GAMMA-1.0)+1.0)*(4.0*GAMMA-(2.0*A0.powi(2)*(GAMMA-1.0))/vcas.powi(2)).powf(-(1.0/(GAMMA-1.0))-1.0))/vcas
}

/// Computes impact pressure from true airspeed (subsonic) for scalar values of TAS, Pamb, and rho
pub fn tas_to_qc_subsonic(vtas: &f64, Pamb: &f64, rho: &f64) -> f64 {
    Pamb * ( (1.0 + ((GAMMA-1.0)/(2.0*GAMMA))*(rho/Pamb)*vtas.powi(2)).powf(GAMMA/(GAMMA-1.0)) - 1.0)
}
/// Computes impact pressure from true airspeed (supersonic) for scalar values of TAS, Pamb, and rho
pub fn tas_to_qc_supersonic(vtas: &f64, Pamb: &f64, rho: &f64, a: &f64) -> f64 {
    ((1.0 + GAMMA)/2.0) * (vtas/a).powi(2) * Pamb * (
        (GAMMA+1.0).powi(2) /
        (4.0*GAMMA - 2.0*(GAMMA-1.0)*(a/vtas).powi(2))
    ).powf(1.0/(GAMMA-1.0))
    - Pamb
}

/// Computes partial derivative of impact pressure with respect to true airspeed for the supersonic case, V >= a
pub fn d_qc_d_vtas_supersonic(vtas: &f64, Pamb: &f64, rho: &f64, a: &f64) -> f64 {
    (vtas*Pamb*(GAMMA+1.0).powf(2.0/(GAMMA-1.0)+1.0))/(a.powi(2)*(4.0*GAMMA-(2.0*a.powi(2)*(GAMMA-1.0))/vtas.powi(2)).powf(1.0/(GAMMA-1.0)))-
    (2.0*Pamb*(GAMMA+1.0).powf(2.0/(GAMMA-1.0)+1.0)*(4.0*GAMMA-(2.0*a.powi(2)*(GAMMA-1.0))/vtas.powi(2)).powf(-(1.0/(GAMMA-1.0))-1.0))/vtas
}
/// Computes partial derivative of impact pressure with respect to true airspeed for the supersonic case. V < a
pub fn d_qc_d_vtas_subsonic(vtas: &f64, Pamb: &f64, rho: &f64) -> f64 {
    rho*vtas*((0.5*rho*vtas.powi(2)*(GAMMA - 1.0))/(GAMMA*Pamb) + 1.0).powf(GAMMA/(GAMMA-1.0)-1.0)
}
