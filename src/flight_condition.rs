use crate::atmos::*;
use crate::position::*;
use crate::airspeed::*;

// #[derive(Default)]
pub struct FlightCondition {
    Position: Position,
    Speed: Speed,
    Atmos: Atmos,
}

impl FlightCondition {
    pub fn new() -> Self {
        let obj = Self {
            Position: Position::new(),
            Speed: Speed::new(),
            Atmos: Atmos::new(&vec![0.0]),
        };
        // obj.Speed.set_parent(...);

        // TODO:
        // pass parent ref to Position, Speed, Atmos
        // In each model, notify parent when something changed
        // FlightCondition responds to update state accordingly
        return obj   
    }
}
