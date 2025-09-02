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
    timestamp: u64,
}

impl Location {
    pub fn new(lat: f64, lon: f64, alt: f64, speed: f64, heading: f64, timestamp: u64) -> Self {
        Self {
            lat,
            lon,
            alt,
            speed,
            heading,
            timestamp,
        }
    }

    pub fn set_lat(&mut self, new_lat: f64) {
        self.lat = new_lat;
    }

    pub fn get_lat(&self) -> f64 {
        self.lat
    }

    pub fn set_lon(&mut self, new_lon: f64) {
        self.lon = new_lon;
    }

    pub fn get_lon(&self) -> f64 {
        self.lon
    }

    pub fn set_ts(&mut self, ts: u64) {
        self.timestamp = ts;
    }
}

impl GpsSensor for Location {
    fn read_location(&mut self) {}
}
