#![allow(non_snake_case)]
use std::time::Instant;

use ndarray::prelude::*;
use ndarray::meshgrid;

// use crate::flight_condition::*;
// use crate::position::*;
use crate::atmos::*;
use crate::utils::*;

mod constants;
// mod position;
mod atmos;
// mod airspeed;
// mod flight_condition;
mod utils;

fn main() {
    // let mut rng = rand::rng();
    // let min = 0.0;
    // let max = 85000.0;
    
    // Generate a vector of 5k random f64 floats between 0.0 and 10.0
    // let h: Vec<f64> = (0..1_000_000)
    //     .map(|_| rng.random_range(min..max))
    //     .collect();
    let tic = Instant::now();
    let mut atmos = Atmos::new();
    // let alt = vec2dim(&Array1::linspace(0.0, 85_000.0, 5), 1, Some(2)).unwrap().to_owned();
    // let d_isa = vec2dim(&Array1::linspace(-15.0, 30.0, 3), 2, Some(2)).unwrap().to_owned();

    let alt = Array::linspace(0., 85_000., 5000);
    let d_isa = Array::linspace(-15.0, 30.0, 3000);
    let (alt, d_isa) = meshgrid((&alt, &d_isa), ndarray::MeshIndex::IJ);
    
    // let alt = ArrayD::from_elem(IxDyn(&[]), 12000.0);
    // let d_isa = ArrayD::from_elem(IxDyn(&[]), 0.0);
    // println!("alt={alt}");
    atmos.update(alt, d_isa);
    // println!("atmos={atmos}");

    let dur = tic.elapsed();
    println!("Time elapsed: {:?}", dur);




    // let mut fc = FlightCondition::new();
    // println!("FlightCondition looks like this:\n{fc:?}");
    // fc.set_altitude(&[5000.0, 10000.0], AltitudeType::Geopotential, None);
    // fc.set_TAS(&[100.0, 100.0]);

    // println!("FlightCondition looks like this:\n{fc:?}");

    // println!("h={h:?}");
    // println!("atmos looks like this:\n{atmos}");
}

