use crate::utils::CsvError;
use csv::StringRecord;

pub fn filter_records<F>(records: &[StringRecord], filter: F) -> Result<Vec<StringRecord>, CsvError>
where
    F: Fn(&StringRecord) -> bool,
{
    let filtered = records.iter()
        .filter(|rec| filter(rec))
        .cloned()
        .collect();
    Ok(filtered)
}
