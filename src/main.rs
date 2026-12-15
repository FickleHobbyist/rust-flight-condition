#![allow(non_snake_case)]
#![allow(unused)]
#![allow(clippy::upper_case_acronyms)]
#![allow(clippy::needless_return)]
use std::time::Instant;
use std::vec;

use crate::flight_condition::*;
use crate::position::*;
use rand::prelude::*;

mod airspeed;
mod atmos;
mod constants;
mod flight_condition;
mod position;
mod utils;

// mod chat;
fn main() {
    let mut rng = rand::rng();
    let min = 0.0;
    let max = 15000.0;

    let n = 100;
    let num_pts = 10_000;
    println!("Running {n} repeats with {num_pts} evaluation points.");
    let tic = Instant::now();
    // Generate a vector of random f64 floats between 0.0 and 10.0
    let h: Vec<f64> = (0..num_pts)
        .map(|_| rng.random_range(min..=max))
        .collect();

    for _ in 1..=n {
        let mut fc = FlightCondition::new();
        let vcas = vec![300.0; h.len()];
        let dT_ISA = vec![0.0; h.len()];
        fc.set_altitude(&h, AltitudeType::Geometric, Some(&dT_ISA));
        fc.set_CAS(&vcas);
    }
    let dur = tic.elapsed();
    println!("Time elapsed: {:?}", dur);
    println!("Avg exec time: {:?}", dur / n);

    // Print the flight condition submodels

    let mut fc = FlightCondition::new();

    let h = [
        // -300.0,
        0.0,
        1000.0,
        2000.0,
        3000.0,
        4000.0,
        5000.0,
        // 10000.0,
        // 12000.0,
        // 73000.0,
        // 85000.0,
    ];
    
    let vcas = vec![300.0; h.len()];

    let dT_ISA = vec![0.0; h.len()];

    fc.set_altitude(&h, AltitudeType::Geometric, Some(&dT_ISA));
    fc.set_CAS(&vcas);


    println!("Altitude:\n{}", fc.Position.Altitude);
    println!("Atmosphere:\n{}", fc.Atmos);
    println!("Speed:\n{}", fc.Speed);

    // println!("h={h:?}");
    // println!("atmos looks like this:\n{atmos}");
}
