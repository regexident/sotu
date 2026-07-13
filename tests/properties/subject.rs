//! The system under test: the engine around a fixture machine.
//!
//! A subject takes the same operations as the model. It reports each result
//! with the types of the model, so that a test compares the two with `assert_eq!`.

use sotu::Machine;
use sotu::blocking::{Behavior, StateMachine, Uninitialized};

use crate::harness::{Failing, Fault, Input, Log, discard_drops};
use crate::model::{
    self, Active, Configuration, Description, Failed, Failure, Name, Response, Step, Termination,
};

/// A machine that a property test drives, with its description for the model.
pub trait Fixture: Behavior<Event = Input, Error = Fault> + 'static {
    /// The number of event kinds that the machine answers.
    const KINDS: u32;

    /// Returns a machine value without data.
    fn new() -> Self;

    /// Returns the description of the machine for the model.
    fn description() -> Description;

    /// Returns the name and the data of the active leaf `state`.
    fn leaf(state: &Self::State) -> (Name, Option<u32>);

    /// Returns the state that the leaf `leaf` has with the data `data`. The data
    /// is the value of an active state.
    fn state(leaf: Name, data: Option<u32>) -> Self::State;

    /// Returns the name of the exit point `exit_point`.
    fn exit_point(exit_point: &Self::ExitPoint) -> Name;
}

/// Returns the configuration with the leaf `leaf` and its data `data`.
pub fn configuration_of(description: &Description, leaf: Name, data: Option<u32>) -> Configuration {
    let path = description.path(leaf);
    let last = path.len() - 1;

    Configuration {
        active: path
            .into_iter()
            .enumerate()
            .map(|(depth, name)| Active {
                name,
                data: data.filter(|_| depth == last),
            })
            .collect(),
    }
}

/// A fixture machine with its engine, its context and the description of its
/// hierarchy.
pub struct Subject<F: Fixture> {
    machine: StateMachine<F>,
    log: Log,
    description: Description,
}

impl<F> Subject<F>
where
    F: Fixture + Machine<Context<'static, 'static> = Log>,
{
    /// Runs the initial transition of a new machine without failing calls.
    pub fn start() -> (Self, Step<(), Failed>) {
        discard_drops();

        let mut log = Log::default();
        let result = Uninitialized::new(F::new()).try_init(&mut log);
        let trace = log.finish();
        let (machine, result) = match result {
            Ok(machine) => (machine, Ok(())),
            Err(failure) => (
                failure.machine,
                Err(Failed {
                    error: failure.error.0,
                    recovered: failure.recovered,
                }),
            ),
        };
        let subject = Self {
            machine,
            log,
            description: F::description(),
        };

        (subject, Step { result, trace })
    }

    /// Handles `input`. Its payload bits select the functions that fail.
    pub fn send(&mut self, input: Input) -> Step<Response, Failure> {
        self.log.begin(input, input.bits);

        let result = self.machine.handle(input, &mut self.log);
        let trace = self.log.finish();

        Step {
            result: result.map(Self::response).map_err(Self::failure),
            trace,
        }
    }

    /// Calls `reset`. The failure flags `failing` select the functions that
    /// fail.
    pub fn reset(&mut self, failing: Failing) -> Step<(), Failed> {
        self.log.begin(Input::default(), failing.0);

        let result = self.machine.try_reset(&mut self.log);
        let trace = self.log.finish();

        Step {
            result: result.map_err(|failed| Failed {
                error: failed.error.0,
                recovered: failed.recovered,
            }),
            trace,
        }
    }

    /// Re-creates the machine at `configuration`. The data of the machine
    /// stays, and the machine has no history and runs no behavior.
    pub fn resume(self, configuration: &Configuration) -> Self {
        let Self {
            machine,
            log,
            description,
        } = self;
        let machine = machine.into_inner();

        // The old leaf dropped its data, which the model does not report for a
        // re-creation.
        discard_drops();

        let Some(leaf) = configuration.active.last() else {
            panic!("the configuration has no state");
        };
        let state = F::state(leaf.name, leaf.data);

        Self {
            machine: Uninitialized::new(machine).resume(state),
            log,
            description,
        }
    }

    /// Returns `true` if the machine has no configuration and did not end.
    pub fn is_poisoned(&self) -> bool {
        self.machine.is_poisoned()
    }

    /// Returns the configuration, or `None` if the machine ended or is
    /// poisoned.
    pub fn configuration(&self) -> Option<Configuration> {
        let (leaf, data) = F::leaf(self.machine.state()?);

        Some(configuration_of(&self.description, leaf, data))
    }

    /// Returns how the machine ended, or `None` if it did not end.
    pub fn termination(&self) -> Option<Termination> {
        let termination = self.machine.termination()?;

        Some(match termination {
            sotu::Termination::Completed => Termination::Completed,
            sotu::Termination::Terminated => Termination::Terminated,
            sotu::Termination::Exited(exit_point) => Termination::Exited(F::exit_point(exit_point)),
        })
    }

    fn response(response: sotu::Response<F>) -> Response {
        match response {
            sotu::Response::Consumed => Response::Consumed,
            sotu::Response::Transitioned => Response::Transitioned,
            sotu::Response::Discarded => Response::Discarded,
            sotu::Response::Deferred(input) => Response::Deferred(input.into()),
            sotu::Response::Terminated => Response::Terminated,
        }
    }

    fn failure(failure: sotu::Failure<F>) -> Failure {
        match failure {
            sotu::Failure::Rejected { event, reason } => Failure::Rejected {
                event: event.into(),
                reason: match reason {
                    sotu::Rejection::Terminated => model::Rejection::Terminated,
                    sotu::Rejection::Poisoned => model::Rejection::Poisoned,
                },
            },
            sotu::Failure::Selection { error, event } => Failure::Selection {
                error: error.0,
                event: event.into(),
            },
            sotu::Failure::Completion { error } => Failure::Completion { error: error.0 },
            sotu::Failure::Execution(failed) => Failure::Execution {
                error: failed.error.0,
                recovered: failed.recovered,
            },
        }
    }
}
