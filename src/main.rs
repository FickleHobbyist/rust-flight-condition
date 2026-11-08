#![allow(non_snake_case)]
use crate::flight_condition::*;
use crate::position::*;

mod constants;
mod position;
mod atmos;
mod airspeed;
mod flight_condition;

// mod chat;
fn main() {
    // let mut rng = rand::rng();
    // let min = 0.0;
    // let max = 85000.0;
    
    // Generate a vector of 5k random f64 floats between 0.0 and 10.0
    // let h: Vec<f64> = (0..1_000_000)
    //     .map(|_| rng.random_range(min..max))
    //     .collect();
    // let tic = Instant::now();
    // let _atmos = atmos::Atmos::new(&h);
    // let dur = tic.elapsed();
    // println!("Time elapsed: {:?}", dur);

    let mut fc = FlightCondition::new();
    println!("FlightCondition looks like this:\n{fc:?}");
    fc.set_altitude(&[5000.0, 10000.0], AltitudeType::Geopotential, None);
    fc.set_TAS(&[100.0, 100.0]);

    println!("FlightCondition looks like this:\n{fc:?}");

    // println!("h={h:?}");
    // println!("atmos looks like this:\n{atmos}");
}

