// TODO
// Compute various altitude types from geopotential and atmospheric properties

use std::fmt;

use crate::atmos::*;
use crate::constants::*;

#[derive(Default, Debug)]
pub struct Position {
    pub Altitude: Altitude,
    Latitude: Vec<f64>,
    Longitude: Vec<f64>,
}
impl Position {
    pub fn new() -> Self {
        Self {
            Altitude: Altitude::new(),
            Latitude: vec![0.0],
            Longitude: vec![0.0],
        }
    }
}

pub enum AltitudeType {
    Geopotential,
    Geometric,
    Pressure,
    Density,
    Ground,
}
#[derive(Debug)]
pub struct Altitude {
    pub Geopotential:   Vec<f64>,
    pub Geometric:      Vec<f64>,
    pub Pressure:       Vec<f64>,
    pub Density:        Vec<f64>,
    pub Ground:         Vec<f64>,
}
impl Default for Altitude {
    fn default() -> Self {
        Self {
            Geopotential: Default::default(),
            Geometric: Default::default(),
            Pressure: Default::default(),
            Density: Default::default(),
            Ground: vec![f64::NEG_INFINITY],
        }
    }
}
impl fmt::Display for Altitude {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Geopotential: {:?}", self.Geopotential).ok();
        writeln!(f, "Geometric: {:?}", self.Geometric).ok();
        writeln!(f, "Pressure: {:?}", self.Pressure).ok();
        writeln!(f, "Density: {:?}", self.Density).ok();
        writeln!(f, "Ground: {:?}", self.Ground)
    }
}
impl Altitude {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
    pub fn set_altitude(self: &mut Self, atmos: &Atmos, alt: &[f64], alt_type: AltitudeType) {
        // assign proper field
        match alt_type {
            AltitudeType::Geopotential => {self.Geopotential = alt.to_vec()},
            AltitudeType::Geometric => {self.Geometric = alt.to_vec()},
            AltitudeType::Pressure => {self.Pressure = alt.to_vec()},
            AltitudeType::Density => {self.Density = alt.to_vec()},
            AltitudeType::Ground => {self.Ground = alt.to_vec()},
        }
        
        // update other types given atmos
        match alt_type {
            AltitudeType::Geopotential => {
                self.Geometric = alt_geopotential_to_geometric(alt);
            },
            AltitudeType::Geometric => {
                self.Geopotential = alt_geometric_to_geopotential(alt);
            },
            AltitudeType::Pressure => {
                todo!()
            },
            AltitudeType::Density => {
                todo!()
            },
            AltitudeType::Ground => {
                todo!()
            },
        }
    }
}

pub fn alt_geometric_to_geopotential(z: &[f64]) -> Vec<f64> {
    let mut h = Vec::with_capacity(z.len());
    for z_ in z {
        h.push(R_EARTH*z_/(R_EARTH+z_));
    }
    return h
}

pub fn alt_geopotential_to_geometric(h: &[f64]) -> Vec<f64> {
    let mut z = Vec::with_capacity(h.len());
    for h_ in h {
        z.push(R_EARTH*h_/(R_EARTH-h_));
    }
    return z
}