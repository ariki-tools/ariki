//! Local storage with an explicit first-use operation. Losing the database
//! must never turn an ordinary open into an empty capacity pool.

use super::Queue;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[path = "database.rs"]
mod database;
#[path = "permissions.rs"]
mod permissions;
#[path = "private.rs"]
mod private;

pub(super) fn trusted_directory(path: &Path, checkout: &fs::Metadata) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| permissions::directory(&meta, checkout, false))
}

const DATABASE: &str = "capacity.sqlite3";
const AUXILIARY: [&str; 3] = [
    "capacity.sqlite3-journal",
    "capacity.sqlite3-wal",
    "capacity.sqlite3-shm",
];

#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Error {
    Unsafe,
    Missing,
    Occupied,
    SyncUnconfirmed,
    Invalid,
    Unavailable,
    Busy,
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode::*;
        match error.sqlite_error_code() {
            Some(DatabaseCorrupt | NotADatabase) => Self::Invalid,
            Some(DatabaseBusy | DatabaseLocked) => Self::Busy,
            _ => Self::Unavailable,
        }
    }
}

type Result<T> = std::result::Result<T, Error>;

pub struct Store {
    root: PathBuf,
    checkout: PathBuf,
}

impl Store {
    /// The caller selects a private local directory independently of the checkout.
    pub fn new(root: &Path, checkout: &Path) -> Result<Self> {
        let root = root.components().collect();
        let checkout = checkout.canonicalize().map_err(|_| Error::Unsafe)?;
        let store = Self { root, checkout };
        store.validate()?;
        Ok(store)
    }

    fn validate(&self) -> Result<()> {
        private::directory(&self.root, &self.checkout)
    }

    /// Publish only a complete, closed database. Never replace an existing one.
    pub fn initialize(&self) -> Result<()> {
        self.validate()?;
        self.require_empty()?;
        let temp = tempfile::NamedTempFile::new_in(&self.root)
            .map_err(|_| Error::Unavailable)?
            .into_temp_path();
        let db = database::connect(&temp)?;
        let queue = Queue::open(db, Duration::ZERO)?;
        database::mark(&queue.0)?;
        queue.0.close().map_err(|(_, error)| error)?;
        temp.persist_noclobber(self.root.join(DATABASE))
            .map_err(|error| publish_error(error.error.kind()))?;
        fs::File::open(&self.root)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| Error::SyncUnconfirmed)
    }

    fn require_empty(&self) -> Result<()> {
        for name in AUXILIARY.into_iter().chain([DATABASE]) {
            if private::present(&self.root.join(name))? {
                return Err(Error::Occupied);
            }
        }
        Ok(())
    }

    pub fn open(&self, lock_wait: Duration) -> Result<Queue> {
        self.validate()?;
        let path = self.root.join(DATABASE);
        if !private::present(&path)? {
            return Err(Error::Missing);
        }
        for name in AUXILIARY {
            private::sidecar(&self.root.join(name))?;
        }
        let mut db = database::connect(&path)?;
        db.busy_timeout(lock_wait.min(Duration::from_millis(i32::MAX as u64)))?;
        database::verify(&mut db)?;
        Ok(Queue(db))
    }
}

fn publish_error(kind: std::io::ErrorKind) -> Error {
    match kind {
        std::io::ErrorKind::AlreadyExists => Error::Occupied,
        _ => Error::Unavailable,
    }
}

#[cfg(test)]
#[path = "storage_test.rs"]
mod tests;
