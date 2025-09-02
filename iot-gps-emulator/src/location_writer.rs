use std::{
    fs::{self, OpenOptions},
    io::{self, BufWriter, Write},
};

use crate::Location;

pub trait LocationWriter {
    fn write(&mut self, loc: &Location) -> io::Result<()>;
}

pub struct FileLocationWriter {
    file_location: String,
    writer: BufWriter<fs::File>,
}

impl FileLocationWriter {
    pub fn new(file_location: &str) -> io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true) // keep adding new lines
            .open(file_location)?;
        let writer = BufWriter::new(file);
        Ok(FileLocationWriter {
            file_location: file_location.to_string(),
            writer,
        })
    }
}

impl LocationWriter for FileLocationWriter {
    fn write(&mut self, loc: &Location) -> io::Result<()> {
        let json_res = serde_json::to_string(&loc);
        let json = match json_res {
            Ok(j) => j,
            Err(e) => panic!("Error parsing location JSON. {e}"),
        };

        writeln!(self.writer, "{}", json)?;
        self.writer.flush()?;
        Ok(())
    }
}
