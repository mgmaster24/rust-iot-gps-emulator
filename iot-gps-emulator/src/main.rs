mod gps_sensor;
mod location_writer;

use std::{
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use gps_sensor::Location;

use crate::location_writer::{FileLocationWriter, LocationWriter};

fn main() {
    let mut loc = Location::new(37.3875, -122.972, 15.3, 0.0, 270.0, get_time_in_secs());
    let file_writer = FileLocationWriter::new("./output.json");
    let mut lwriter: Box<dyn LocationWriter> = match file_writer {
        Ok(fw) => Box::new(fw),
        Err(e) => panic!("{e}"),
    };

    let hz = 1; // configurable — try 1, 5, 10
    let interval = Duration::from_millis(1000 / hz);
    loop {
        // send out JSON
        if lwriter.write(&loc).is_err() {
            panic!("Failed to write location");
        }

        jitter(&mut loc);

        // Sleep for the desired time
        thread::sleep(interval);
    }
}

fn jitter(loc: &mut Location) {
    loc.set_lat(loc.get_lat() + 0.001);
    loc.set_lon(loc.get_lon() - 0.001);
    loc.set_ts(get_time_in_secs());
}

fn get_time_in_secs() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(n) => n.as_secs(),
        Err(e) => {
            eprintln!("Error getting time: {}", e);
            0
        }
    }
}
