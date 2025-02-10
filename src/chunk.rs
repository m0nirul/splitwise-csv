use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use csv::{ReaderBuilder, WriterBuilder, StringRecord};

pub struct ChunkConfig {
    pub chunk_size: usize,
}

pub struct Chunker {
    config: ChunkConfig,
}

impl Chunker {
    pub fn new(config: ChunkConfig) -> Self {
        Chunker { config }
    }

    pub fn split_csv(&self, input_path: &str, output_prefix: &str) -> std::io::Result<usize> {
        let f = File::open(input_path)?;
        let mut rdr = ReaderBuilder::new().has_headers(true).from_reader(BufReader::new(f));
        let headers = rdr.headers()?.clone();

        let mut chunk_counter = 0;
        let mut record_counter = 0;
        let mut writer: Option<csv::Writer<BufWriter<File>>> = None;
        for result in rdr.records() {
            let record = result?;
            if record_counter % self.config.chunk_size == 0 {
                // start new chunk
                let chunk_file = format!("{}_{:03}.csv", output_prefix, chunk_counter);
                let f = File::create(&chunk_file)?;
                let mut wtr = WriterBuilder::new().has_headers(true).from_writer(BufWriter::new(f));
                wtr.write_record(&headers)?;
                writer = Some(wtr);
                chunk_counter += 1;
            }
            if let Some(ref mut wtr) = writer {
                wtr.write_record(&record)?;
            }
            record_counter += 1;
        }
        // flush last writer
        if let Some(mut wtr) = writer {
            wtr.flush()?;
        }
        Ok(chunk_counter)
    }
}
