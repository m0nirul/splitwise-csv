use std::fs::File;
use std::io::{BufReader, Result as IoResult};

pub fn open_chunk(file_path: &str) -> IoResult<BufReader<File>> {
    let file = File::open(file_path).map_err(|e| {
        eprintln!("Failed to open chunk file '{}': {}", file_path, e);
        e
    })?;
    Ok(BufReader::new(file))
}
