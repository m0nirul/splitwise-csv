use csv::StringRecord;
use std::error::Error;

/// Reads a CSV header from provided reader.
pub fn read_header<R: std::io::Read>(mut rdr: csv::Reader<R>) -> Result<StringRecord, Box<dyn Error>> {
    let header = rdr.headers()?.clone();
    Ok(header)
}

/// Parses a CSV record into a vector of strings.
pub fn parse_record(record: &StringRecord) -> Vec<String> {
    record.iter().map(|s| s.to_string()).collect()
}
