//! Keep the same connection throughout a job. Only a delete that actually
//! matched before an ambiguous commit permits reconciliation by absence.

use super::super::REMOVE;
use super::{Failure, Queue, Reservation, State, binding::Binding};
use rusqlite::{Connection, Result, params};

pub(super) struct Cleanup<'q> {
    pub(super) queue: &'q mut Queue,
    slot: Reservation,
    matched: bool,
    confirmed: bool,
    #[cfg(test)]
    pub(super) lose_ack: bool,
}

impl<'q> Cleanup<'q> {
    pub fn new(queue: &'q mut Queue, slot: Reservation) -> Self {
        Self {
            queue,
            slot,
            matched: false,
            confirmed: false,
            #[cfg(test)]
            lose_ack: false,
        }
    }

    pub fn complete(
        &mut self,
        id: Option<&Binding>,
        state: State,
    ) -> std::result::Result<(), Failure> {
        if self.confirmed {
            return Ok(());
        }
        let slot = &self.slot;
        let matched = &mut self.matched;
        let result = self
            .queue
            .write(|db| reconcile(db, slot, id, state, matched));
        let confirmed = result.map_err(|_| Failure::Storage)?;
        #[cfg(test)]
        if std::mem::take(&mut self.lose_ack) {
            return Err(Failure::Storage);
        }
        self.confirmed = confirmed;
        confirmed.then_some(()).ok_or(Failure::Ownership)
    }
}

fn reconcile(
    db: &Connection,
    slot: &Reservation,
    id: Option<&Binding>,
    state: State,
    matched: &mut bool,
) -> Result<bool> {
    if remove(db, slot, id, state)? == 1 {
        *matched = true;
        return Ok(true);
    }
    Ok(*matched && absent(db, slot)?)
}

fn remove(
    db: &Connection,
    slot: &Reservation,
    id: Option<&Binding>,
    state: State,
) -> Result<usize> {
    // A failed bind commit may have persisted despite reporting an error.
    if let Some(binding) = id {
        let count = binding.finish(db, slot)?;
        if count != 0 || state != State::NotStarted(Failure::Storage) {
            return Ok(count);
        }
    }
    db.execute(REMOVE, params![slot.0.sequence, slot.0.owner, true])
}

fn absent(db: &Connection, slot: &Reservation) -> Result<bool> {
    db.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM tickets WHERE sequence = ?1)",
        [slot.0.sequence],
        |row| row.get(0),
    )
}
