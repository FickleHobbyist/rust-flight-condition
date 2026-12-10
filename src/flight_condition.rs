use crate::atmos::*;
use crate::position::*;
use crate::airspeed::*;

// #[derive(Default)]
#[derive(Debug)]
pub struct FlightCondition {
    pub Position: Position,
    pub Speed: Speed,
    pub Atmos: Atmos,
}
impl FlightCondition {
    pub fn new() -> Self {
        let obj = Self {
            Position: Position::new(),
            Speed: Speed::new(),
            Atmos: Atmos::new(),
        };
        return obj
    }
    // -------------------------------------------
    // Position setters
    pub fn set_altitude(self: &mut Self, alt: &[f64], alt_type: AltitudeType, dT_ISA: Option<&[f64]>) {
        let default_dISA = vec![0.0; alt.len()];
        let dT_ISA = dT_ISA.unwrap_or(&default_dISA);
        
        self.Position.Altitude.set_altitude(&self.Atmos, alt, alt_type);
        self.Atmos.update(&self.Position.Altitude.Geopotential, dT_ISA);
    }

    // -------------------------------------------
    // Speed setters
    pub fn set_IAS(self: &mut Self, val: &[f64]) {
        self.Speed.set_IAS(&self.Atmos, val);
    }
    pub fn set_CAS(self: &mut Self, val: &[f64]) {
        self.Speed.set_CAS(&self.Atmos, val);
    }
    pub fn set_EAS(self: &mut Self, val: &[f64]) {
        self.Speed.set_EAS(&self.Atmos, val);
    }
    pub fn set_TAS(self: &mut Self, val: &[f64]) {
        self.Speed.set_TAS(&self.Atmos, val);
    }
    pub fn set_Mach(self: &mut Self, val: &[f64]) {
        self.Speed.set_Mach(&self.Atmos, val);
    }
}
