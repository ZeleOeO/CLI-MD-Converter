use std::{fs::File, io::BufReader};

pub fn read_file(file_name: &str) -> BufReader<File> {
    let f = File::open(file_name).expect("Error opening File");
    let reader = BufReader::new(f);

    reader
}
