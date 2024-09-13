# splitwise-csv

Efficiently chunk, sort, and filter large CSV files using minimal memory. Designed for data engineers and analysts working with massive datasets.

## Installation

Clone the repository and build with Cargo:

```
git clone https://github.com/yourusername/splitwise-csv.git
cd splitwise-csv
cargo build --release
```

## Usage

Add to your project:

```
[dependencies]
splitwise-csv = "0.1.0"
```

Example (library):

```rust
use splitwise_csv::{chunk_csv, filter_stream, external_merge_sort};

chunk_csv("data.csv", "out_dir", 100000)?;
filter_stream("chunk.csv", |row| row[3] == "active")?;
external_merge_sort("out_dir", "sorted.csv", Some(2))?;
```

Example (CLI, coming soon):

```
cargo run --example chunk data.csv out_dir 100000
```

## Features
* Automatic chunk splitting
* Stream-based filtering
* External merge sorting

## License
MIT