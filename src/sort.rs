use csv::{ReaderBuilder, WriterBuilder, StringRecord};
use tempfile::NamedTempFile;
use std::fs::{File, read_dir};
use std::io::{BufReader, BufWriter};
use anyhow::Result;

/// Performs an external merge sort on CSV chunks inside `chunk_dir` and writes sorted output to `output_path`.
/// If `sort_column` is Some(idx), sort using that zero-based column index.
pub fn external_merge_sort(chunk_dir: &str, output_path: &str, sort_column: Option<usize>) -> Result<()> {
	let mut chunk_paths: Vec<_> = read_dir(chunk_dir)?
		.filter_map(|e| e.ok())
		.filter(|e| e.path().extension().map_or(false, |ext| ext == "csv"))
		.map(|e| e.path())
		.collect();
	chunk_paths.sort();

	let mut readers: Vec<_> = chunk_paths.iter().map(|p| {
		ReaderBuilder::new().has_headers(true).from_reader(BufReader::new(File::open(p).unwrap()))
	}).collect();

	let headers = readers[0].headers()?.clone();
	let mut wtr = WriterBuilder::new().has_headers(true).from_writer(BufWriter::new(File::create(output_path)?));
	wtr.write_record(&headers)?;
	let mut records: Vec<Option<StringRecord>> = readers.iter_mut().map(|rdr| rdr.records().next().transpose().unwrap()).collect();

	while records.iter().any(|r| r.is_some()) {
		let mut min_idx: Option<usize> = None;
		for (i, maybe_rec) in records.iter().enumerate() {
			if let Some(ref cur_rec) = maybe_rec {
				match min_idx {
					None => {
						min_idx = Some(i);
					}
					Some(j) => {
						let cmp = if let Some(col) = sort_column {
							cur_rec.get(col).cmp(&records[j].as_ref().unwrap().get(col))
						} else {
							cur_rec.cmp(records[j].as_ref().unwrap())
						};
						if cmp < std::cmp::Ordering::Equal {
							min_idx = Some(i);
						}
					}
				}
			}
		}
		if let Some(idx) = min_idx {
			let rec = records[idx].take().unwrap();
			wtr.write_record(&rec)?;
			records[idx] = readers[idx].records().next().transpose().unwrap();
		}
	}
	wtr.flush()?;
	Ok(())
}