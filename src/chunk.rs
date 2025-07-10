use crate::utils::CsvError;
use std::fs::File;
use std::io::{BufReader, Seek, SeekFrom};
use csv::{ReaderBuilder, StringRecord};

pub struct CsvChunk {
    pub start: u64,
    pub end: u64,
}

impl CsvChunk {
    pub fn read_chunk(path: &str, chunk: &CsvChunk) -> Result<Vec<StringRecord>, CsvError> {
        let mut file = File::open(path)?;
        file.seek(SeekFrom::Start(chunk.start))?;
        let reader = BufReader::new(file);
        let mut csv_reader = ReaderBuilder::new()
            .has_headers(false)
            .from_reader(reader);
        let mut records = Vec::new();
        let mut bytes_read = chunk.start;
        for result in csv_reader.records() {
            let record = result?;
            bytes_read += record.as_byte_record().len() as u64;
            if bytes_read > chunk.end {
                break;
            }
            records.push(record);
        }
        Ok(records)
    }
}
