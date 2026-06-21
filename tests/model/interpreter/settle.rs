//! The end of a transition: failures of behaviors.

use super::super::observation::Call;
use super::run::{Finish, Reached, Run};

impl Run<'_> {
    /// Ends the processing of a segment.
    pub(super) fn settle(&mut self, reached: Result<Reached, Call>) -> Finish {
        match reached {
            Err(error) => self.fail(error),
            Ok(Reached::Ended) => Finish::Ended,
            Ok(Reached::Settled) => Finish::Stable,
        }
    }

    /// Handles the failure of a behavior during a transition: the machine
    /// drops its configuration and is poisoned.
    fn fail(&mut self, error: Call) -> Finish {
        self.abandon();
        self.poisoned = true;

        Finish::Execution {
            error,
            recovered: false,
        }
    }
}
