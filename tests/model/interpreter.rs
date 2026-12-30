//! The interpreter: executes a [`Description`] with the rules of the
//! specification.
//!
//! The configuration is a list of the active states from the outermost down to
//! the leaf, and every question about the hierarchy is answered by walking
//! names. A transition segment has one shape in all cases: pop the active states
//! down to a depth, run the effect, and push the states of the path to the
//! target. Nothing here shares code with the planner or the drivers of the
//! library.

mod history;
mod run;
mod segment;
mod settle;
mod submachine;

use std::mem;

use run::{Finish, Run, Status, Store};

use super::description::Event;
use super::observation::{
    Call, Configuration, Failed, Failure, Rejection, Response, Step, Termination,
};
use super::vertex::{Description, VertexKind};

/// A machine that the model runs.
///
/// The model holds the description, the status, what the machine keeps between
/// operations (the counter and the history) and the calls that fail. It keeps
/// no trace. Each operation returns the calls that it made.
#[derive(Clone, Debug)]
pub struct Model {
    description: Description,
    status: Status,
    store: Store,
    armed: Vec<Call>,
}

impl Model {
    /// Returns an uninitialized model of `description`.
    ///
    /// # Panics
    ///
    /// Panics with the reason if the model cannot execute the description.
    pub fn new(description: Description) -> Self {
        if let Err(inconsistency) = description.validate() {
            panic!("the model cannot execute the description: {inconsistency}");
        }

        Self {
            description,
            status: Status::Uninitialized,
            store: Store::default(),
            armed: Vec::new(),
        }
    }

    /// Makes each call of the same function as `call` fail until `disarm`.
    pub fn arm(&mut self, call: Call) {
        self.armed.push(call);
    }

    /// Makes no call fail.
    pub fn disarm(&mut self) {
        self.armed.clear();
    }

    /// Returns the configuration, or `None` if the machine ended or is
    /// poisoned.
    pub fn configuration(&self) -> Option<&Configuration> {
        match &self.status {
            Status::Active(configuration) => Some(configuration),
            Status::Uninitialized | Status::Terminated(_) | Status::Poisoned => None,
        }
    }

    /// Returns how the machine ended, or `None` if it did not end.
    pub fn termination(&self) -> Option<Termination> {
        match self.status {
            Status::Terminated(termination) => Some(termination),
            Status::Uninitialized | Status::Active(_) | Status::Poisoned => None,
        }
    }

    /// Returns `true` if a failure left the machine without a configuration
    /// and without a termination.
    pub fn is_poisoned(&self) -> bool {
        self.status == Status::Poisoned
    }

    /// Runs the initial transition of a machine that is not initialized.
    ///
    /// # Panics
    ///
    /// Panics if the machine was initialized before.
    pub fn init(&mut self) -> Step<(), Failed> {
        assert_eq!(
            self.status,
            Status::Uninitialized,
            "the model is initialized, so `reset` is the call that starts it again"
        );

        self.restart(Configuration::default())
    }

    /// Drops the configuration without exit behaviors and runs the initial
    /// transition. It works in every status.
    ///
    /// # Panics
    ///
    /// Panics if the machine is not initialized.
    pub fn reset(&mut self) -> Step<(), Failed> {
        let configuration = match &self.status {
            Status::Uninitialized => panic!("the model is not initialized, so `init` starts it"),
            Status::Active(configuration) => configuration.clone(),
            Status::Terminated(_) | Status::Poisoned => Configuration::default(),
        };

        self.restart(configuration)
    }

    /// Puts the machine in `configuration` and runs no behavior. The history
    /// of the machine is empty afterwards.
    ///
    /// # Panics
    ///
    /// Panics if `configuration` is not a path from the top region to a simple,
    /// final or submachine state, if its data does not fit the states, or if
    /// the configuration inside a submachine state is not a configuration of
    /// its child in the same sense.
    pub fn start_at(&mut self, configuration: &Configuration) {
        Self::check_configuration(&self.description, configuration);

        self.store.forget_history();
        self.status = Status::Active(configuration.clone());
    }

    /// Panics if `configuration` is no configuration of `description` that
    /// `start_at` accepts.
    fn check_configuration(description: &Description, configuration: &Configuration) {
        let Some(leaf) = configuration.leaf() else {
            panic!("the configuration has no state");
        };
        let path = description.path(leaf);

        assert_eq!(
            configuration.names(),
            path,
            "the configuration is no path from the top region to its leaf"
        );

        for active in &configuration.active {
            let vertex = description.vertex(active.name);

            assert_eq!(
                vertex.data,
                active.data.is_some(),
                "the data of `{}` does not fit the vertex",
                active.name
            );
        }

        let vertex = description.vertex(leaf);

        match (&vertex.child, &configuration.inside) {
            (Some(child), Some(inside)) => Self::check_configuration(&child.description, inside),
            (Some(_), None) => panic!("the submachine state `{leaf}` has no configuration inside"),
            (None, Some(_)) => panic!("the state `{leaf}` is no submachine state"),
            (None, None) => assert!(
                matches!(vertex.kind, VertexKind::Simple | VertexKind::Final),
                "the leaf `{leaf}` is a composite state or a choice"
            ),
        }
    }

    /// Handles `event`.
    ///
    /// # Panics
    ///
    /// Panics if the machine is not initialized.
    pub fn handle(&mut self, event: Event) -> Step<Response, Failure> {
        let configuration = match &self.status {
            Status::Uninitialized => panic!("the model is not initialized"),
            Status::Terminated(_) => return Self::reject(event, Rejection::Terminated),
            Status::Poisoned => return Self::reject(event, Rejection::Poisoned),
            Status::Active(configuration) => configuration.clone(),
        };
        let mut run = Run::new(
            &self.description,
            &self.armed,
            event,
            configuration,
            mem::take(&mut self.store),
        );
        let result = run.dispatch(event);
        let trace = mem::take(&mut run.trace);

        self.store = run.take_store();
        self.status = run.into_status();

        Step { result, trace }
    }

    fn reject(event: Event, reason: Rejection) -> Step<Response, Failure> {
        Step {
            result: Err(Failure::Rejected { event, reason }),
            trace: Vec::new(),
        }
    }

    fn restart(&mut self, configuration: Configuration) -> Step<(), Failed> {
        let mut run = Run::new(
            &self.description,
            &self.armed,
            Event::default(),
            configuration,
            mem::take(&mut self.store),
        );

        // The history is empty before the initial transition runs, so a
        // completion transition of that step records into an empty history.
        run.abandon();
        run.history.clear();
        run.reset_fields();

        let finish = run.start();
        let trace = mem::take(&mut run.trace);
        let result = match finish {
            Finish::Stable | Finish::Ended | Finish::Completed => Ok(()),
            // A failing completion function leaves the machine active, which
            // `recovered` reports for these two calls.
            Finish::Completion(error) => Err(Failed {
                error,
                recovered: true,
            }),
            Finish::Execution { error, recovered } => Err(Failed { error, recovered }),
            Finish::Left(..) => {
                panic!("the initial transition of a root machine left through an exit point")
            }
        };

        self.store = run.take_store();
        self.status = run.into_status();

        Step { result, trace }
    }
}
