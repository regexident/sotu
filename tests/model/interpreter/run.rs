//! One operation of the model on a copy of its configuration.

use std::collections::BTreeMap;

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

/// The state of a segment after its last entry.
pub(super) enum Reached {
    Settled,
    Ended,
}

/// The end of the processing of one transition and of its completion events.
pub(super) enum Finish {
    Stable,
    Ended,
    Completion(Call),
    Execution { error: Call, recovered: bool },
}

/// The run of one operation: the description, the calls that fail, the event
/// and the configuration that the operation changes.
pub(super) struct Run<'model> {
    pub(super) description: &'model Description,
    armed: &'model [Call],
    pub(super) event: Event,
    pub(super) trace: Vec<Call>,
    pub(super) active: Vec<Active>,

    /// The counter of the machine, which the effects change and the choices
    /// read.
    pub(super) counter: u32,

    /// The records of the composite states with history, which the exits of
    /// the run add and the restorations remove. A record is the list of the
    /// active states from the outermost down to the leaf at the time of the
    /// exit.
    pub(super) history: BTreeMap<Name, Vec<Active>>,

    /// The active states at the start of the transition that runs now, taken
    /// after the exit behavior of its leaf. It is `None` until that leaf has
    /// exited. A composite state that a later segment of the same transition
    /// exits records it if the composite state is in it, which is a composite
    /// state that contained the leaf.
    pub(super) departed: Option<Vec<Active>>,

    /// The leaf that has exited but whose data is still alive. A transition
    /// that goes to a choice keeps its exited leaf until the choice has
    /// returned a target that is not a choice, if a composite state with history
    /// that stays active during the first segment could still record it.
    pub(super) held: Option<Active>,
    pub(super) ended: Option<Termination>,
    pub(super) poisoned: bool,

    /// Set while the recovery target is entered. A failure in this phase
    /// poisons the machine, and the recovery function does not run again.
    pub(super) recovering: bool,
}

impl<'model> Run<'model> {
    pub(super) fn new(
        description: &'model Description,
        armed: &'model [Call],
        event: Event,
        active: Vec<Active>,
        counter: u32,
        history: BTreeMap<Name, Vec<Active>>,
    ) -> Self {
        Self {
            description,
            armed,
            event,
            trace: Vec::new(),
            active,
            counter,
            history,
            departed: None,
            held: None,
            ended: None,
            poisoned: false,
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
        })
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
    pub(super) fn dispatch(&mut self, event: Event) -> Result<Response, Failure> {
        let selected = match self.select() {
            Ok(selected) => selected,
            Err(error) => return Err(Failure::Selection { error, event }),
        };
        let Some((source, answer)) = selected else {
            return Ok(Response::Discarded);
        };
        let (local, target) = match answer {
            // Selection passes over every `Unhandled` answer.
            Answer::Unhandled => return Ok(Response::Discarded),
            Answer::Handled => return Ok(Response::Consumed),
            Answer::Defer => return Ok(Response::Deferred(event)),
            Answer::Transition(target) => (false, target),
            Answer::LocalTransition(target) => (true, target),
        };
        let depth = self.boundary_depth(source, local, &target);

        self.departed = None;

        let reached = self.segment(depth, &target);

        match self.settle(reached) {
            Finish::Stable => Ok(Response::Transitioned),
            Finish::Ended => Ok(Response::Terminated),
            Finish::Completion(error) => Err(Failure::Completion { error }),
            Finish::Execution { error, recovered } => Err(Failure::Execution { error, recovered }),
        }
    }

    /// Runs the initial transition of the machine.
    pub(super) fn start(&mut self) -> Finish {
        let initial = self.description.initial;
        let reached = self.segment(0, &initial);

        self.settle(reached)
    }
}
