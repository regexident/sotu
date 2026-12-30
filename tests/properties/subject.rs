//! The system under test: the engine around a fixture machine.
//!
//! A subject takes the same operations as the model. It reports each result
//! with the types of the model, so that a test compares the two with `assert_eq!`.

use sotu::Machine;
use sotu::blocking::{Behavior, StateMachine, Uninitialized};

use crate::harness::{Failing, Fault, Input, Kinds, Log, discard_drops};
use crate::model::{
    self, Active, Configuration, Description, Failed, Failure, Name, Response, Step, Termination,
};

/// The operations of a subject, whatever the mode of its engine is.
pub trait Run: Sized {
    /// The machine that the subject runs.
    type Fixture: Fixture;

    /// Runs the initial transition of a new machine without failing calls.
    fn start() -> (Self, Step<(), Failed>);

    /// Handles `input`. Its payload bits select the functions that fail.
    fn send(&mut self, input: Input) -> Step<Response, Failure>;

    /// Calls `reset`. The failure flags `failing` select the functions that
    /// fail.
    fn reset(&mut self, failing: Failing) -> Step<(), Failed>;

    /// Re-creates the machine at `configuration`. The data of the machine
    /// stays, and the machine has no history and runs no behavior.
    fn resume(self, configuration: &Configuration) -> Self;

    /// Returns `true` if the machine has no configuration and did not end.
    fn is_poisoned(&self) -> bool;

    /// Returns the configuration, or `None` if the machine ended or is
    /// poisoned.
    fn configuration(&self) -> Option<Configuration>;

    /// Returns how the machine ended, or `None` if it did not end.
    fn termination(&self) -> Option<Termination>;
}

/// A machine that a property test drives, with its description for the model.
///
/// The trait does not name the mode of the engine. A fixture implements
/// [`sotu::blocking::Behavior`] or [`sotu::awaitable::Behavior`] in addition.
pub trait Fixture: Machine<Event = Input, Error = Fault> + 'static {
    /// The number of event kinds that the machine answers.
    const KINDS: u32;

    /// Whether the machine has choice functions, so that its events may ask
    /// them to fail.
    const CHOICES: bool = false;

    /// `true` if the fixture has submachine states, so that its events can fail
    /// their exit behaviors alone.
    const SUBMACHINES: bool = false;

    /// Returns a machine value without data.
    fn new() -> Self;

    /// Returns the description of the machine for the model.
    fn description() -> Description;

    /// Returns the name and the data of the active leaf `state`.
    fn leaf(state: &Self::State) -> (Name, Option<u32>);

    /// Returns the state that the leaf `leaf` has with the data `data`. The data
    /// is the value of an active state.
    fn state(leaf: Name, data: Option<u32>) -> Self::State;

    /// Returns the configuration of the machine in `state`, for the
    /// description `description` of the machine.
    ///
    /// The configuration of a leaf follows from its name and its data. A
    /// machine with submachine states replaces this function, because the
    /// configuration of a child lies inside the configuration of its parent
    /// and the child keeps it in its field.
    fn configuration(&self, description: &Description, state: &Self::State) -> Configuration {
        let (leaf, data) = Self::leaf(state);

        configuration_of(description, leaf, data)
    }

    /// Returns the state that the machine has after a re-creation at
    /// `configuration`. The configuration is valid for the description of the
    /// machine.
    ///
    /// A machine with submachine states replaces this function, because the
    /// configuration inside a submachine state is the state of its child. The
    /// replacement gives the field of the submachine state that state.
    fn resumed(&mut self, configuration: &Configuration) -> Self::State {
        let Some(leaf) = configuration.active.last() else {
            panic!("the configuration has no state");
        };

        Self::state(leaf.name, leaf.data)
    }

    /// Returns the name of the exit point `exit_point`.
    fn exit_point(exit_point: &Self::ExitPoint) -> Name;

    /// Returns the argument of the strategy of the events of the machine.
    fn kinds() -> Kinds {
        Kinds {
            count: Self::KINDS,
            choices: Self::CHOICES,
            submachines: Self::SUBMACHINES,
        }
    }
}

/// Returns the leaf of the child in `field`.
///
/// A parent whose submachine state is active has a child with a leaf. Only the
/// generated fixtures with submachine states use the function.
pub fn child_leaf<C: Machine>(field: &sotu::Submachine<C>) -> &C::State {
    let Some(leaf) = field.state() else {
        panic!("the child of an active submachine state has a leaf");
    };

    leaf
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
        inside: None,
    }
}

/// A fixture machine with its engine, its context and the description of its
/// hierarchy.
pub struct Subject<F: Fixture + Behavior> {
    machine: StateMachine<F>,
    log: Log,
    description: Description,
}

impl<F> Subject<F>
where
    F: Fixture + Behavior + Machine<Context<'static, 'static> = Log>,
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
            result: result.map(response).map_err(failure),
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
        let mut machine = machine.into_inner();

        // The child of a submachine state keeps its history in its field, and a
        // re-creation has no history.
        machine.reset_submachines();

        // The old leaf dropped its data, which the model does not report for a
        // re-creation.
        discard_drops();

        let state = machine.resumed(configuration);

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
        Some(
            self.machine
                .configuration(&self.description, self.machine.state()?),
        )
    }

    /// Returns how the machine ended, or `None` if it did not end.
    pub fn termination(&self) -> Option<Termination> {
        self.machine.termination().map(termination::<F>)
    }
}

impl<F> Run for Subject<F>
where
    F: Fixture + Behavior + Machine<Context<'static, 'static> = Log>,
{
    type Fixture = F;

    fn start() -> (Self, Step<(), Failed>) {
        Self::start()
    }

    fn send(&mut self, input: Input) -> Step<Response, Failure> {
        Self::send(self, input)
    }

    fn reset(&mut self, failing: Failing) -> Step<(), Failed> {
        Self::reset(self, failing)
    }

    fn resume(self, configuration: &Configuration) -> Self {
        Self::resume(self, configuration)
    }

    fn is_poisoned(&self) -> bool {
        Self::is_poisoned(self)
    }

    fn configuration(&self) -> Option<Configuration> {
        Self::configuration(self)
    }

    fn termination(&self) -> Option<Termination> {
        Self::termination(self)
    }
}

/// Returns the response of the model that `response` stands for.
pub fn response<F: Fixture>(response: sotu::Response<F>) -> Response {
    match response {
        sotu::Response::Consumed => Response::Consumed,
        sotu::Response::Transitioned => Response::Transitioned,
        sotu::Response::Discarded => Response::Discarded,
        sotu::Response::Deferred(input) => Response::Deferred(input.into()),
        sotu::Response::Terminated => Response::Terminated,
    }
}

/// Returns the failure of the model that `failure` stands for.
pub fn failure<F: Fixture>(failure: sotu::Failure<F>) -> Failure {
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

/// Returns the termination of the model that `termination` stands for.
pub fn termination<F: Fixture>(termination: &sotu::Termination<F>) -> Termination {
    match termination {
        sotu::Termination::Completed => Termination::Completed,
        sotu::Termination::Terminated => Termination::Terminated,
        sotu::Termination::Exited(exit_point) => Termination::Exited(F::exit_point(exit_point)),
    }
}
