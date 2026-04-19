use am_core::AmResult;

pub trait KvEngine: Send + Sync {
    fn get(&self, cf: &str, key: &[u8]) -> AmResult<Option<Vec<u8>>>;
    fn put(&self, cf: &str, key: &[u8], value: &[u8]) -> AmResult<()>;
    fn delete(&self, cf: &str, key: &[u8]) -> AmResult<()>;
    fn scan_prefix(&self, cf: &str, prefix: &[u8]) -> AmResult<Vec<(Vec<u8>, Vec<u8>)>>;
}
