use std::fs::File;
use std::io::{BufRead, BufReader, Result};

pub struct CsvStreamReader<R: BufRead> {
    reader: R,
}

impl CsvStreamReader<BufReader<File>> {
    pub fn from_path(path: &str) -> Result<Self> {
        let file = File::open(path)?;
        Ok(Self {
            reader: BufReader::new(file),
        })
    }
}

impl<R: BufRead> CsvStreamReader<R> {
    pub fn lines(&mut self) -> impl Iterator<Item = Result<String>> + '_ {
        self.reader.by_ref().lines()
    }
}
