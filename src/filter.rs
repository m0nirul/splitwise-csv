use csv::{ReaderBuilder, WriterBuilder, StringRecord};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use anyhow::Result;

/// Stream-based CSV filter: applies a row predicate and outputs matching rows to stdout.
pub fn filter_stream<F>(csv_path: &str, predicate: F) -> Result<()>
where
	F: Fn(&StringRecord) -> bool,
{
	let file = File::open(csv_path)?;
	let mut rdr = ReaderBuilder::new().has_headers(true).from_reader(BufReader::new(file));
	let headers = rdr.headers()?.clone();
	let mut wtr = WriterBuilder::new().has_headers(true).from_writer(BufWriter::new(std::io::stdout()));
	wtr.write_record(&headers)?;
	for result in rdr.records() {
		let record = result?;
		if predicate(&record) {
			wtr.write_record(&record)?;
		}
	}
	wtr.flush()?;
	Ok(())
}