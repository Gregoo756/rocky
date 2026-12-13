//! All quantities shall be given in SI units

// TODO:
// add change in mass as fuel burns;
// when config is made remember that there are different gravities on different planets

const TIME_STEP: f64 = 0.001;
const EARTH_GRAVITY: f64 = 9.81;

fn main() {
    // rocket parameters (will come from config)
    let mass: f64 = 0.1;
    let thrust: f64 = 6.0;
    let burn_time: f64 = 2.0;
    let gravity = EARTH_GRAVITY;

    let mut height: f64 = 0.0;
    let mut apogee: f64 = 0.0;
    let mut velocity: f64 = 0.0;
    let mut flight_time: f64 = 0.0;
    let mut time_to_apogee: f64 = 0.0;

    loop {
        let current_thrust = if flight_time < burn_time { thrust } else { 0.0 };

        let acceleration: f64 = (current_thrust / mass) - gravity;
        velocity += acceleration * TIME_STEP;
        height += velocity * TIME_STEP;
        flight_time += TIME_STEP;

        if height > apogee {
            apogee = height;
            time_to_apogee = flight_time;
        }

        if height <= 0.0 {
            break;
        }
    }
    println!(
        "Apogee height: {apogee:.2} m\nFlight time: {flight_time:.2} s\nTime to apogee: {time_to_apogee:.2} s"
    );
}
