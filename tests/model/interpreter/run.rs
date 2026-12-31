//! One operation of the model on a copy of its configuration.

use std::collections::BTreeMap;
use std::mem;

use super::super::description::{Answer, Counting, Event, Name, Rule, Target};
use super::super::observation::{
    Active, Call, CallKind, Configuration, Failure, Response, Termination,
};
use super::super::vertex::{Description, VertexKind};

/// The status of a machine between two operations.
#[derive(Clone, Eq, PartialEq, Debug)]
pub(super) enum Status {
    Uninitialized,
    Active(Configuration),
    Terminated(Termination),
    Poisoned,
}

/// What a machine keeps between two operations, apart from its configuration.
///
/// The counter and the history belong to one machine. The child of a submachine
/// state is a machine of its own, so each submachine state has a store of its
/// own, in the store of its parent.
#[derive(Default, Clone, Debug)]
pub(super) struct Store {
    /// The data of the machine that the effects change and the choices read.
    /// It keeps its value across `reset` and `start_at`, as a field of a
    /// machine does.
    pub(super) counter: u32,

    /// For each composite state with history, the active states from the
    /// outermost down to the leaf at the time of its last record. A restoration
    /// leaves the entry. The end of a run and `start_at` remove all of them.
    pub(super) history: BTreeMap<Name, Vec<Active>>,

    /// The store of the child of each submachine state, by the name of the
    /// state.
    pub(super) children: BTreeMap<Name, Store>,

    /// The record of the child of each submachine state, by the name of the
    /// state: the leaf that the child had when it stopped being active through
    /// an exit.
    pub(super) records: BTreeMap<Name, Active>,
}

impl Store {
    /// Removes the history and the records of this machine and of every child,
    /// without an entry in a trace. The counters stay, because they are data of
    /// the machines.
    pub(super) fn forget_history(&mut self) {
        self.history.clear();
        self.records.clear();

        for child in self.children.values_mut() {
            child.forget_history();
        }
    }
}

/// The state of a segment after its last entry.
pub(super) enum Reached {
    Settled,
    Ended,
    /// The completion function of the child of a submachine state failed while
    /// the segment entered the child. The child is active in the state that it
    /// entered last, and the completion event is consumed.
    CompletionFailed(Call),
    /// A segment reached the exit point with that name. The machine exited
    /// every state and ran the effect of the segment, so it has no state.
    Left(Name),
}

/// The answer of a machine to an event: its result, or the exit point that its
/// transition reached. The machine that owns the submachine state maps the exit
/// point and runs the rest of the transition. The exit point carries the
/// failure from which the machine recovered, if it recovered on the way.
pub(super) enum Answered {
    Done(Result<Response, Failure>),
    Left(Name, Option<Call>),
}

/// The end of the processing of one transition and of its completion events.
pub(super) enum Finish {
    Stable,
    Ended,
    Left(Name, Option<Call>),
    /// A child reached a final state in its top region and stays in it. A root
    /// machine ends in this case, so the run of a root never finishes with this
    /// value.
    Completed,
    Completion(Call),
    Execution {
        error: Call,
        recovered: bool,
    },
}

/// The part that a machine plays in an operation.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(super) enum Role {
    /// The machine is the root. A final state in its top region ends it.
    Root,

    /// The machine is the child of a submachine state and handles an event
    /// that the event map projected. A final state in its top region completes
    /// the submachine state and stays active. A failure in a transition that
    /// the child selected makes the child recover, if it has a recovery
    /// function.
    Selecting,

    /// The machine is the child of a submachine state, and a transition of the
    /// parent enters or exits it. A failure is a failure of the transition of
    /// the parent, so the child never recovers. The entry can end at an exit
    /// point.
    Driven,
}

/// The run of one operation: the description, the calls that fail, the event
/// and the configuration that the operation changes.
pub(super) struct Run<'model> {
    pub(super) description: &'model Description,
    pub(super) armed: &'model [Call],
    pub(super) event: Event,
    pub(super) role: Role,
    pub(super) trace: Vec<Call>,
    pub(super) active: Vec<Active>,

    /// The configuration of the child of the active leaf, if the leaf is a
    /// submachine state whose child is active.
    pub(super) inside: Option<Box<Configuration>>,

    /// The counter of the machine, which the effects change and the choices
    /// read.
    pub(super) counter: u32,

    /// The records of the composite states with history, which the steps of
    /// the run add and the restorations only read. A record is the list of the
    /// active states from the outermost down to the leaf, directly after the
    /// exit behavior of the leaf.
    pub(super) history: BTreeMap<Name, Vec<Active>>,

    /// The stores of the children of the submachine states.
    pub(super) children: BTreeMap<Name, Store>,

    /// The records of the children of the submachine states.
    pub(super) records: BTreeMap<Name, Active>,

    /// The leaf that the running transition exited and keeps until it ends. A
    /// run that left through an exit point as a child hands it to its parent,
    /// which keeps it as the record.
    pub(super) held: Option<Active>,

    pub(super) ended: Option<Termination>,
    pub(super) poisoned: bool,

    /// Set when a child reached a final state in its top region.
    pub(super) completed: bool,

    /// Set while the recovery target is entered. A failure in this phase
    /// poisons the machine, and the recovery function does not run again.
    pub(super) recovering: bool,
}

impl<'model> Run<'model> {
    pub(super) fn new(
        description: &'model Description,
        armed: &'model [Call],
        event: Event,
        configuration: Configuration,
        store: Store,
    ) -> Self {
        Self {
            description,
            armed,
            event,
            role: Role::Root,
            trace: Vec::new(),
            active: configuration.active,
            inside: configuration.inside,
            counter: store.counter,
            history: store.history,
            children: store.children,
            records: store.records,
            held: None,
            ended: None,
            poisoned: false,
            completed: false,
            recovering: false,
        }
    }

    pub(super) fn into_status(self) -> Status {
        if let Some(termination) = self.ended {
            return Status::Terminated(termination);
        }

        if self.poisoned {
            return Status::Poisoned;
        }

        Status::Active(Configuration {
            active: self.active,
            inside: self.inside,
        })
    }

    /// Returns what the machine keeps after the operation, and leaves the
    /// run without it.
    pub(super) fn take_store(&mut self) -> Store {
        Store {
            counter: self.counter,
            history: mem::take(&mut self.history),
            children: mem::take(&mut self.children),
            records: mem::take(&mut self.records),
        }
    }

    // MARK: Recording

    /// Appends `call` to the trace and fails if the call is armed.
    pub(super) fn record(&mut self, call: Call) -> Result<(), Call> {
        self.trace.push(call);

        match self.armed.iter().any(|armed| armed.same_function(&call)) {
            true => Err(call),
            false => Ok(()),
        }
    }

    /// Returns the call of kind `kind` for the active state at `index`, with
    /// the data that it holds now.
    pub(super) fn call_at(&self, kind: CallKind, index: usize) -> Call {
        let active = &self.active[index];

        Call {
            kind,
            name: active.name,
            data: active.data,
        }
    }

    /// Runs the effect of `target`, if it has one. A failing effect does not
    /// change the counter.
    pub(super) fn run_effect(&mut self, target: &Target) -> Result<(), Call> {
        let Some(effect) = target.effect else {
            return Ok(());
        };

        self.record(Call::effect(effect))?;

        let counting = self
            .description
            .counting
            .iter()
            .find(|(name, _)| *name == effect)
            .map(|(_, counting)| *counting);

        match counting {
            Some(Counting::Clear) => self.counter = 0,
            Some(Counting::Add(amount)) => self.counter += amount,
            None => {}
        }

        Ok(())
    }

    // MARK: Selection

    /// Offers the event to the active states, the leaf first. Returns the
    /// state that answers and its answer, or `None` if no state answers.
    ///
    /// A final state has no handler, so the offer skips it.
    fn select(&mut self) -> Result<Option<(Name, Answer)>, Call> {
        let description = self.description;

        for index in (0..self.active.len()).rev() {
            let vertex = description.vertex(self.active[index].name);

            if vertex.kind == VertexKind::Final {
                continue;
            }

            let call = self.call_at(CallKind::Event, index);

            self.record(call)?;

            match self.answer(&vertex.handler, index) {
                Answer::Unhandled => {}
                answer => return Ok(Some((vertex.name, answer))),
            }
        }

        Ok(None)
    }

    /// Returns the answer of the first rule that matches the event, and adds
    /// the bump of the rule to the data of the state at `index`.
    pub(super) fn answer(&mut self, rules: &[Rule], index: usize) -> Answer {
        let event = self.event;
        let Some(rule) = rules.iter().find(|rule| rule.when.matches(&event)) else {
            return Answer::Unhandled;
        };

        if let Some(value) = &mut self.active[index].data {
            *value += rule.bump;
        }

        rule.answer
    }

    // MARK: Operations

    /// Selects the answer to `event` and executes it.
    ///
    /// If the active leaf is a submachine state whose child can receive the
    /// event, the child receives it first. The handler of the submachine state
    /// and the handlers of its containing states receive it only if the child
    /// leaves it unhandled.
    ///
    /// This is the operation of a root machine, which has no continuation.
    pub(super) fn dispatch(&mut self, event: Event) -> Result<Response, Failure> {
        match self.answer_event(event) {
            Answered::Done(result) => result,
            Answered::Left(..) => {
                panic!("the root machine left through the exit point of a child")
            }
        }
    }

    /// Selects the answer to `event` and executes it, or returns the transition
    /// of a child that leaves through an exit point to the machine that owns
    /// the submachine state.
    pub(super) fn answer_event(&mut self, event: Event) -> Answered {
        if let Some(answered) = self.offer_to_child(event) {
            return answered;
        }

        let selected = match self.select() {
            Ok(selected) => selected,
            Err(error) => return Answered::Done(Err(Failure::Selection { error, event })),
        };
        let Some((source, answer)) = selected else {
            return Answered::Done(Ok(Response::Discarded));
        };
        let (local, target) = match answer {
            // Selection passes over every `Unhandled` answer.
            Answer::Unhandled => return Answered::Done(Ok(Response::Discarded)),
            Answer::Handled => return Answered::Done(Ok(Response::Consumed)),
            Answer::Defer => return Answered::Done(Ok(Response::Deferred(event))),
            Answer::Transition(target) => (false, target),
            Answer::LocalTransition(target) => (true, target),
        };

        let depth = self.boundary_depth(source, local, &target);

        let reached = self.segment(depth, &target);
        let finish = self.settle(reached);

        Self::answered(finish)
    }

    /// Returns the result of an event that ended with `finish`.
    pub(super) fn result_of(finish: Finish) -> Result<Response, Failure> {
        match finish {
            Finish::Stable | Finish::Completed => Ok(Response::Transitioned),
            Finish::Ended => Ok(Response::Terminated),
            Finish::Completion(error) => Err(Failure::Completion { error }),
            Finish::Execution { error, recovered } => Err(Failure::Execution { error, recovered }),
            Finish::Left(..) => {
                panic!("a transition that leaves through an exit point has no result of its own")
            }
        }
    }

    /// Maps the exit point `exit_point` of the child of the submachine state
    /// `name` with the continuation of that state, and returns the target of
    /// this machine.
    ///
    /// The mapping is a pure function, so it is no call in the trace. The
    /// validation of the description makes sure that it maps every exit point.
    pub(super) fn map_exit_point(&self, name: Name, exit_point: Name) -> Target {
        let Some(reply) = self
            .description
            .vertex(name)
            .replies
            .iter()
            .find(|reply| reply.exit_point == exit_point)
        else {
            panic!("the continuation of `{name}` maps no exit point `{exit_point}`");
        };

        reply.target
    }

    /// Returns what an event that ended with `finish` answers.
    pub(super) fn answered(finish: Finish) -> Answered {
        match finish {
            Finish::Left(exit_point, failure) => Answered::Left(exit_point, failure),
            other => Answered::Done(Self::result_of(other)),
        }
    }

    /// Runs the initial transition of the machine.
    pub(super) fn start(&mut self) -> Finish {
        let initial = self.description.initial;
        let reached = self.segment(0, &initial);

        self.settle(reached)
    }

    /// Runs the transition to `target` in place of the initial transition.
    pub(super) fn start_at_target(&mut self, target: &Target) -> Finish {
        let reached = self.segment(0, target);

        self.settle(reached)
    }

    /// Runs the transition of the entry point `entry_point` in place of the
    /// initial transition. The validation of the description makes sure that
    /// the machine has the entry point.
    pub(super) fn start_through(&mut self, entry_point: Name) -> Finish {
        let Some(target) = self.description.entry_point(entry_point).copied() else {
            panic!("the machine has no entry point `{entry_point}`");
        };
        self.start_at_target(&target)
    }
}
