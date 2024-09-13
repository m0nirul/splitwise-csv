use std::fs::{File, create_dir_all};
use std::io::{BufReader, BufWriter, Write};
use csv::{ReaderBuilder, WriterBuilder};
use anyhow::Result;

/// Splits a large CSV at `input_path` into chunks, each with up to `chunk_size` records. Chunks are written to `out_dir`.
pub fn chunk_csv(input_path: &str, out_dir: &str, chunk_size: usize) -> Result<()> {
	create_dir_all(out_dir)?;
	let file = File::open(input_path)?;
	let mut rdr = ReaderBuilder::new().has_headers(true).from_reader(BufReader::new(file));
	let headers = rdr.headers()?.clone();
	let mut chunk_idx = 0;
	let mut record_count = 0;
	let mut wtr: Option<csv::Writer<BufWriter<File>>> = None;

	for result in rdr.records() {
		let record = result?;
		if record_count % chunk_size == 0 {
			if let Some(writer) = wtr.take() { writer.flush()?; }
			let chunk_path = format!("{}/chunk_{:05}.csv", out_dir, chunk_idx);
			let out_file = File::create(chunk_path)?;
			let mut writer = WriterBuilder::new().has_headers(true).from_writer(BufWriter::new(out_file));
			writer.write_record(&headers)?;
			wtr = Some(writer);
			chunk_idx += 1;
		}
		if let Some(writer) = wtr.as_mut() {
			writer.write_record(&record)?;
		}
		record_count += 1;
	}
	if let Some(writer) = wtr { writer.flush()?; }
	Ok(())
}