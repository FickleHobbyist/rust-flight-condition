#![allow(non_snake_case)]
#![allow(unused)]
#![allow(clippy::upper_case_acronyms)]
#![allow(clippy::needless_return)]
use std::vec;

use crate::flight_condition::*;
use crate::position::*;

mod constants;
mod position;
mod atmos;
mod airspeed;
mod flight_condition;
mod utils;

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

    println!("{:?}", atmos::H_BASE);

    let mut fc = FlightCondition::new();
    // println!("FlightCondition looks like this:\n{fc:?}");

    let h = [
        // -300.0,
        0.0,
        5000.0, 
        10000.0,
        12000.0,
        // 73000.0, 
        // 85000.0,
    ];

    // let vtas = [
    //     100.0; 7
    // ];

    let vcas = vec![100.0; h.len()];

    let dT_ISA = vec![0.0; h.len()];

    fc.set_altitude(&h, AltitudeType::Geometric, Some(&dT_ISA));
    fc.set_CAS(&vcas);

    println!("Altitude:\n{}", fc.Position.Altitude);
    println!("Atmosphere:\n{}", fc.Atmos);

    println!("Speed:\n{}", fc.Speed);

    // println!("h={h:?}");
    // println!("atmos looks like this:\n{atmos}");
}

