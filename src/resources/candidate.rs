//! Use the exact snapshot for deletion. NULL-safe comparisons prevent a
//! pre-launch observation from retiring a subsequently bound job.

use super::Leader;
use rusqlite::{Connection, Result, Row, params};

pub(super) struct Candidate {
    sequence: i64,
    token: [u8; 16],
    pub(super) boot: [u8; 16],
    pub(super) scope: i64,
    pub(super) supervisor: i32,
    pub(super) birth: i64,
    pub(super) leader: Option<Leader>,
}

pub(super) fn snapshot(db: &Connection) -> Result<Vec<Candidate>> {
    let mut statement = db.prepare(RESERVED)?;
    statement.query_map([], read)?.collect()
}

fn read(row: &Row<'_>) -> Result<Candidate> {
    let leader = match (row.get(6)?, row.get(7)?) {
        (Some(pid), Some(started)) => Some(Leader { pid, started }),
        (None, None) => None,
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    Ok(Candidate {
        sequence: row.get(0)?,
        token: row.get(1)?,
        boot: row.get(2)?,
        scope: row.get(3)?,
        supervisor: row.get(4)?,
        birth: row.get(5)?,
        leader,
    })
}

impl Candidate {
    fn remove(&self, db: &Connection) -> Result<usize> {
        let pid = self.leader.map(|leader| leader.pid);
        let started = self.leader.map(|leader| leader.started);
        let args = params![
            self.sequence,
            self.token,
            self.boot,
            self.scope,
            self.supervisor,
            self.birth,
            pid,
            started
        ];
        db.execute(RETIRE, args)
    }
}

pub(super) fn retire(db: &Connection, rows: &[Candidate]) -> Result<usize> {
    rows.iter()
        .try_fold(0, |sum, row| Ok(sum + row.remove(db)?))
}

const RESERVED: &str = "
SELECT sequence, owner, boot, scope, supervisor, birth, leader, started
FROM tickets WHERE reserved = 1";

const RETIRE: &str = "
DELETE FROM tickets WHERE reserved = 1 AND sequence = ?1 AND owner = ?2
AND boot = ?3 AND scope = ?4 AND supervisor = ?5 AND birth = ?6
AND leader IS ?7 AND started IS ?8";
