mod gps_sensor;

use gps_sensor::Location;

fn main() {
    let loc = Location::new(37.3875, -122.972, 15.3, 0.0, 270.0, 169000000);
    let json_res = serde_json::to_string_pretty(&loc);
    let json = match json_res {
        Ok(j) => j,
        Err(e) => panic!("Error parsing location JSON. {e}"),
    };

    println!("JSON Location: {json}");
}
