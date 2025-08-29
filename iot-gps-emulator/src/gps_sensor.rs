use serde::{Deserialize, Serialize};

trait GpsSensor {
    fn read_location(&mut self);
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Location {
    lat: f64,
    lon: f64,
    alt: f64,
    speed: f64,
    heading: f64,
    timestamp: i64,
}

impl Location {
    pub fn new(lat: f64, lon: f64, alt: f64, speed: f64, heading: f64, timestamp: i64) -> Self {
        Self {
            lat,
            lon,
            alt,
            speed,
            heading,
            timestamp,
        }
    }
}
