// TODO
// Compute various altitude types from geopotential and atmospheric properties

#[derive(Default)]
pub struct Position {
    Altitude: Altitude,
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
#[derive(Debug)]
pub struct Altitude {
    Geopotential: f64,
    Geometric: f64,
    Pressure: f64,
    Density: f64,
    Ground: f64,
}
impl Default for Altitude {
    fn default() -> Self {
        Self {
            Geopotential: Default::default(),
            Geometric: Default::default(),
            Pressure: Default::default(),
            Density: Default::default(),
            Ground: f64::NEG_INFINITY,
        }
    }
}
impl Altitude {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}