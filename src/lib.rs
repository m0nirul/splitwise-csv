//! splitwise-csv: Efficient Rust utilities for chunking, filtering, and sorting large CSV files with minimal memory usage.

pub mod chunk;
pub mod filter;
pub mod sort;

pub use chunk::chunk_csv;
pub use filter::filter_stream;
pub use sort::external_merge_sort;