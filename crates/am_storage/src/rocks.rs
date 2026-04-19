#![cfg(feature = "rocksdb-backend")]

use std::path::Path;
use std::sync::Arc;

use am_core::{AmError, AmResult};
use rocksdb::{ColumnFamilyDescriptor, DB, IteratorMode, Options};

use crate::column_family::default_column_families;
use crate::engine::KvEngine;

pub struct RocksDbEngine {
    db: Arc<DB>,
}

impl RocksDbEngine {
    pub fn open(path: impl AsRef<Path>) -> AmResult<Self> {
        let mut options = Options::default();
        options.create_if_missing(true);
        options.create_missing_column_families(true);

        let descriptors = default_column_families()
            .into_iter()
            .map(|name| ColumnFamilyDescriptor::new(name, Options::default()))
            .collect::<Vec<_>>();

        let db = DB::open_cf_descriptors(&options, path, descriptors)
            .map_err(|err| AmError::Storage(err.to_string()))?;
        Ok(Self { db: Arc::new(db) })
    }

    fn cf_handle(&self, cf: &str) -> AmResult<&rocksdb::BoundColumnFamily<'_>> {
        self.db
            .cf_handle(cf)
            .ok_or_else(|| AmError::Storage(format!("column family not found: {cf}")))
    }
}

impl KvEngine for RocksDbEngine {
    fn get(&self, cf: &str, key: &[u8]) -> AmResult<Option<Vec<u8>>> {
        self.db
            .get_cf(self.cf_handle(cf)?, key)
            .map_err(|err| AmError::Storage(err.to_string()))
    }

    fn put(&self, cf: &str, key: &[u8], value: &[u8]) -> AmResult<()> {
        self.db
            .put_cf(self.cf_handle(cf)?, key, value)
            .map_err(|err| AmError::Storage(err.to_string()))
    }

    fn delete(&self, cf: &str, key: &[u8]) -> AmResult<()> {
        self.db
            .delete_cf(self.cf_handle(cf)?, key)
            .map_err(|err| AmError::Storage(err.to_string()))
    }

    fn scan_prefix(&self, cf: &str, prefix: &[u8]) -> AmResult<Vec<(Vec<u8>, Vec<u8>)>> {
        let handle = self.cf_handle(cf)?;
        let rows = self
            .db
            .iterator_cf(handle, IteratorMode::Start)
            .filter_map(|row| row.ok())
            .filter_map(|(key, value)| {
                if key.starts_with(prefix) {
                    Some((key.to_vec(), value.to_vec()))
                } else {
                    None
                }
            })
            .collect();
        Ok(rows)
    }
}
