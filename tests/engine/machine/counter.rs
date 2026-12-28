//! The data of the state `Counting` of the machines with state data, and the
//! log that shows its life.
//!
//! The destructor of a [`Counter`] appends the record [`Record::Dropped`] to the
//! log that every behavior of its machine writes to. The log therefore shows the
//! moment at which the data dies, relative to the behaviors.

use core::cell::RefCell;
use std::rc::Rc;
use std::vec::Vec;

pub(crate) type Log = Rc<RefCell<Vec<Record>>>;

/// One call of a behavior or one drop of data, with the value of the counter
/// that the call saw.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Record {
    Entry(u32),
    Event(u32),
    Completion(u32),
    Exit(u32),
    Dropped(u32),

    /// The call of the effect function, which sees no counter.
    Effect,

    /// The call of the choice function, which sees no counter.
    Choice,
}

/// The data of the state `Counting`.
pub(crate) struct Counter {
    pub(crate) value: u32,
    pub(crate) log: Log,
}

impl Counter {
    pub(crate) fn new(value: u32, log: &Log) -> Self {
        Self {
            value,
            log: Rc::clone(log),
        }
    }
}

impl Clone for Counter {
    fn clone(&self) -> Self {
        Self::new(self.value, &self.log)
    }
}

impl Drop for Counter {
    fn drop(&mut self) {
        self.log.borrow_mut().push(Record::Dropped(self.value));
    }
}
