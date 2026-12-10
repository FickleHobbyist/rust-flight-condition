use std::collections::HashMap;
use std::{fmt, sync::LazyLock};
use ndarray::{Data, RawData, prelude::*};
// use ndarray::A
use ndarray::{OwnedRepr};
use ninterp::strategy::Step;
use ninterp::{interpolator::{Extrapolate, Interp1D, Interp1DBase}};

use crate::utils::BatchQuery;

use crate::constants::*;




static INTERPS: LazyLock<HashMap<String,Interp1DBase<OwnedRepr<f64>, Step>>> =
    LazyLock::new(|| {
        let mut map: HashMap<String,Interp1DBase<OwnedRepr<f64>, Step>> = HashMap::with_capacity(4);

        // println!("Initializing Interp1D (This prints only once)...");
        let h_base = array![0.0, 11000.0, 20000.0, 32000.0, 47000.0, 51000.0, 71000.0, 84852.0];
        let pamb_base = array![P0, 22632.1, 5474.89, 868.019, 110.906, 66.9389, 3.95642, f64::NAN];
        let tamb_base = array![T0, 216.65, 216.65, 228.65, 270.65, 270.65, 214.65, 186.946];
        let t_lapse = array![-0.0065, 0.0, 0.001, 0.0028, 0.0, -0.0028, -0.002, f64::NAN];

        map.insert("h_base".to_string(), Interp1D::new(
            h_base.clone(),
            h_base.clone(),
            Step::lower(),
            Extrapolate::Clamp,
        )
        .unwrap());

        map.insert("pamb_base".to_string(), Interp1D::new(
            h_base.clone(),
            pamb_base,
            Step::lower(),
            Extrapolate::Clamp,
        )
        .unwrap());

        map.insert("tamb_base".to_string(), Interp1D::new(
            h_base.clone(),
            tamb_base,
            Step::lower(),
            Extrapolate::Clamp,
        )
        .unwrap());
        
        map.insert("t_lapse".to_string(), Interp1D::new(
            h_base,
            t_lapse,
            Step::lower(),
            Extrapolate::Clamp,
        )
        .unwrap());

        map

    }
);

// let hb: Interp1DBase<OwnedRepr<[f64; 8]>, Step>


#[derive(Debug)]
pub struct Atmos {
    pub Pamb:   ArrayD<f64>, // ambient (static) pressure
    pub Tamb:   ArrayD<f64>, // ambient (static) temperature
    pub rho:    ArrayD<f64>, // density
    pub a:      ArrayD<f64>, // speed of sound
    pub mu:     ArrayD<f64>, // dynamic viscosity
    pub nu:     ArrayD<f64>, // kinematic viscosity
    pub dT_ISA: ArrayD<f64>, // temperature increment from standard day
}
impl Default for Atmos {
    fn default() -> Self {
        
        Self {
            Pamb: ArrayD::from_elem(IxDyn(&[]), P0),
            Tamb: ArrayD::from_elem(IxDyn(&[]), T0),
            rho:  ArrayD::from_elem(IxDyn(&[]), RHO0),
            a:  ArrayD::from_elem(IxDyn(&[]), A0),
            mu: Default::default(),
            nu: Default::default(),
            dT_ISA: Default::default(),
        }
    }
}
impl fmt::Display for Atmos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "dT_ISA=({:?})", self.dT_ISA).ok();
        writeln!(f, "Pamb=({:?})", self.Pamb).ok();
        writeln!(f, "Tamb=({:?})", self.Tamb).ok();
        writeln!(f, "rho=({:?})", self.rho).ok();
        writeln!(f, "a=({:?})", self.a).ok();
        writeln!(f, "mu=({:?})", self.mu).ok();
        writeln!(f, "nu=({:?})", self.nu)
    }
}
impl Atmos {
    pub fn new() -> Self {
        let obj: Atmos = Self {
            ..Default::default()
        };
        // obj.update(&[0.0], &[0.0]);
        return obj
    }
    pub fn update<S>(self: &mut Self, h_geopotential: &ArrayBase<S, IxDyn>, dT_ISA: &ArrayBase<S, IxDyn>)
    where 
        S: Data<Elem = f64>,
    {

        let h_query = BatchQuery::from_grids(&[&h_geopotential]).unwrap();
        let h_t_query = BatchQuery::from_grids(&[&h_geopotential, &dT_ISA]).unwrap();
        
        let broadcast_ = |x: &ArrayBase<S, IxDyn>| x.broadcast(IxDyn(&h_t_query.broadcast_shape())).unwrap().to_owned();

        self.dT_ISA = broadcast_(dT_ISA);

        let h_base: ArrayBase<S,IxDyn> = h_query.interpolate(INTERPS.get("h_base").unwrap()).unwrap();
        let pamb_base = h_query.interpolate(INTERPS.get("pamb_base").unwrap()).unwrap();
        let tamb_base = h_query.interpolate(INTERPS.get("tamb_base").unwrap()).unwrap() + dT_ISA;
        let t_lapse = h_query.interpolate(INTERPS.get("t_lapse").unwrap()).unwrap();

        let dh = h_geopotential - h_base;
        
        self.Tamb = &tamb_base + &dh * &t_lapse;

        // Preallocate Pamb
        self.Pamb = Array::zeros(h_t_query.broadcast_shape());
        azip!((
            // Parameters
            rv in &mut self.Pamb,
            &pb in &broadcast_(pamb_base),
            &tb in &broadcast_(tamb_base),
            &tamb in &self.Tamb,
            &tl in &broadcast_(&t_lapse),
            &dh in &broadcast_(&dh)
        ) { // calculate Pamb conditionally on lapse rate
            *rv = if tl.abs() < 1e-12 {
                // isothermal layer
                pb * (-(G0*dh) / (R*tb)).exp()        
            } else {
                // non-isothermal layer
                pb * (tb/tamb).powf(G0/(R*tl))
            };
        });

        self.rho = &self.Pamb / (R*&self.Tamb);

        self.a = (GAMMA * R * &self.Tamb).sqrt();
        
        self.mu = (MU_REF)*((&self.Tamb/T_REF).powf(3.0/2.0))*((T_REF + SUTHERLAND_CONST)/(&self.Tamb+SUTHERLAND_CONST));

        self.nu = &self.mu / &self.rho;
    }

    // pub fn in_imperial(&self) {
    //     // TODO
    // }
}