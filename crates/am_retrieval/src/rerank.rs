pub fn top_k<T>(mut rows: Vec<T>, k: usize) -> Vec<T> {
    rows.truncate(k);
    rows
}
