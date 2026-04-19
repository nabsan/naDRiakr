use std::collections::HashMap;

use am_core::AmResult;
use parking_lot::RwLock;

use crate::engine::KvEngine;

#[derive(Default)]
pub struct MemKvEngine {
    inner: RwLock<HashMap<(String, Vec<u8>), Vec<u8>>>,
}

impl KvEngine for MemKvEngine {
    fn get(&self, cf: &str, key: &[u8]) -> AmResult<Option<Vec<u8>>> {
        Ok(self.inner.read().get(&(cf.to_string(), key.to_vec())).cloned())
    }

    fn put(&self, cf: &str, key: &[u8], value: &[u8]) -> AmResult<()> {
        self.inner
            .write()
            .insert((cf.to_string(), key.to_vec()), value.to_vec());
        Ok(())
    }

    fn delete(&self, cf: &str, key: &[u8]) -> AmResult<()> {
        self.inner.write().remove(&(cf.to_string(), key.to_vec()));
        Ok(())
    }

    fn scan_prefix(&self, cf: &str, prefix: &[u8]) -> AmResult<Vec<(Vec<u8>, Vec<u8>)>> {
        let mut rows = self
            .inner
            .read()
            .iter()
            .filter_map(|((stored_cf, key), value)| {
                if stored_cf == cf && key.starts_with(prefix) {
                    Some((key.clone(), value.clone()))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        rows.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::MemKvEngine;
    use crate::engine::KvEngine;

    #[test]
    fn put_and_get_roundtrip() {
        let engine = MemKvEngine::default();
        engine.put("cf", b"key", b"value").unwrap();

        let loaded = engine.get("cf", b"key").unwrap();
        assert_eq!(loaded, Some(b"value".to_vec()));
    }

    #[test]
    fn scan_prefix_filters_keys() {
        let engine = MemKvEngine::default();
        engine.put("cf", b"turn/1", b"a").unwrap();
        engine.put("cf", b"turn/2", b"b").unwrap();
        engine.put("cf", b"memory/1", b"c").unwrap();

        let rows = engine.scan_prefix("cf", b"turn/").unwrap();
        assert_eq!(rows.len(), 2);
    }
}
