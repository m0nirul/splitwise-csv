use std::io;
use std::fmt;
use std::error::Error as StdError;

#[derive(Debug)]
pub enum CsvError {
    Io(io::Error),
    Parse(csv::Error),
    InvalidChunk(String),
    InvalidFilter(String),
    InvalidSort(String),
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::Io(e) => write!(f, "IO error: {}", e),
            CsvError::Parse(e) => write!(f, "CSV parse error: {}", e),
            CsvError::InvalidChunk(e) => write!(f, "Chunk error: {}", e),
            CsvError::InvalidFilter(e) => write!(f, "Filter error: {}", e),
            CsvError::InvalidSort(e) => write!(f, "Sort error: {}", e),
        }
    }
}

impl StdError for CsvError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            CsvError::Io(e) => Some(e),
            CsvError::Parse(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for CsvError {
    fn from(err: io::Error) -> Self {
        CsvError::Io(err)
    }
}

impl From<csv::Error> for CsvError {
    fn from(err: csv::Error) -> Self {
        CsvError::Parse(err)
    }
}
