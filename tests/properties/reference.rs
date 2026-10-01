//! The reference side of a property test: the model, the steps that a test
//! case takes and the strategy that picks them.
//!
//! A step is one of three operations. An event goes to `handle`. A reset runs
//! `reset`, which works in every status. A resume re-creates the machine at a
//! configuration and runs no behavior.
//!
//! The strategy weights the steps by the status of the model. A machine that
//! ended or is poisoned can only take `reset` or `resume` to work again, so
//! these steps get a higher weight there.

use std::collections::BTreeSet;
use std::marker::PhantomData;

use proptest::prelude::*;
use proptest::strategy::Union;
use proptest_state_machine::ReferenceStateMachine;

use crate::harness::{Failing, Input, fails};
use crate::model::{
    Answer, Call, CallKind, Configuration, Description, Failed, Failure, Model, Name, Response,
    Step, Target, VertexKind,
};
use crate::subject::{Fixture, configuration_of};

/// One step of a test case.
#[derive(Clone, Debug)]
pub enum Move {
    /// Handle the event.
    Send(Input),
    /// Reset the machine with the given failing calls.
    Reset(Failing),
    /// Re-create the machine at the configuration, without running a behavior.
    Resume(Configuration),
}

/// What the model reported for the last step.
#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Last {
    Started(Step<(), Failed>),
    Handled(Step<Response, Failure>),
    Reset(Step<(), Failed>),
    Resumed,
}

/// The state of the reference: the model and the result of its last step.
#[derive(Clone, Debug)]
pub struct Expected {
    pub model: Model,
    pub last: Last,
}

/// The reference state machine of the fixture `F`.
pub struct Reference<F>(PhantomData<fn() -> F>);

impl<F: Fixture> ReferenceStateMachine for Reference<F> {
    type State = Expected;
    type Transition = Move;

    fn init_state() -> BoxedStrategy<Expected> {
        let mut model = Model::new(F::description());
        let step = model.init();

        Just(Expected {
            model,
            last: Last::Started(step),
        })
        .boxed()
    }

    fn transitions(expected: &Expected) -> BoxedStrategy<Move> {
        let model = &expected.model;
        let (send, reset) = match model.configuration() {
            Some(_) => (20, 1),
            None if model.is_poisoned() => (2, 6),
            None => (3, 3),
        };
        let mut steps = vec![
            (
                send,
                any_with::<Input>(F::kinds()).prop_map(Move::Send).boxed(),
            ),
            (reset, any::<Failing>().prop_map(Move::Reset).boxed()),
            (
                1,
                any_configuration(&F::description())
                    .prop_map(Move::Resume)
                    .boxed(),
            ),
        ];

        if let Some(current) = model.configuration() {
            steps.push((2, Just(Move::Resume(current.clone())).boxed()));
        }

        Union::new_weighted(steps).boxed()
    }

    fn apply(mut expected: Expected, step: &Move) -> Expected {
        let description = F::description();
        let model = &mut expected.model;

        expected.last = match step {
            Move::Send(input) => {
                arm(model, &description, input.bits);

                let step = model.handle((*input).into());

                model.disarm();

                Last::Handled(step)
            }
            Move::Reset(failing) => {
                arm(model, &description, failing.0);

                let step = model.reset();

                model.disarm();

                Last::Reset(step)
            }
            Move::Resume(configuration) => {
                model.start_at(configuration);

                Last::Resumed
            }
        };

        expected
    }
}

/// Returns the strategy of the configurations that name a leaf of
/// `description`, with random data where the leaf has data.
fn any_configuration(description: &Description) -> BoxedStrategy<Configuration> {
    let leaves: Vec<Name> = description
        .vertices
        .iter()
        .filter(|vertex| matches!(vertex.kind, VertexKind::Simple | VertexKind::Final))
        .map(|vertex| vertex.name)
        .collect();
    let description = description.clone();

    (proptest::sample::select(leaves), 0..4096_u32)
        .prop_map(move |(leaf, value)| {
            let data = description.vertex(leaf).data.then_some(value);

            configuration_of(&description, leaf, data)
        })
        .boxed()
}

/// Makes the model fail the calls that the failure flags `bits` select, in the
/// same way as the fixtures fail them.
pub fn arm(model: &mut Model, description: &Description, bits: u32) {
    for vertex in &description.vertices {
        let composite = vertex.kind == VertexKind::Composite;
        let declared = [
            (
                CallKind::Event,
                matches!(vertex.kind, VertexKind::Simple | VertexKind::Composite),
            ),
            (CallKind::Entry, vertex.entry),
            (CallKind::Exit, vertex.exit),
            (CallKind::Completion, vertex.completion.is_some()),
            (CallKind::Choice, vertex.kind == VertexKind::Choice),
        ];

        for (kind, declared) in declared {
            if declared && fails(bits, kind, composite) {
                model.arm(Call::of(kind, vertex.name));
            }
        }
    }

    if fails(bits, CallKind::Effect, false) {
        for effect in effects(description) {
            model.arm(Call::effect(effect));
        }
    }
}

/// Returns the names of the effects that the description uses.
fn effects(description: &Description) -> BTreeSet<Name> {
    let mut targets = vec![&description.initial];

    targets.extend(description.recovery.as_ref());

    for vertex in &description.vertices {
        let rules = vertex
            .handler
            .iter()
            .chain(vertex.completion.iter().flatten());

        targets.extend(vertex.initial.as_ref());
        targets.extend(
            vertex
                .history
                .as_ref()
                .and_then(|history| history.default.as_ref()),
        );
        targets.extend(vertex.branches.iter().map(|branch| &branch.target));
        targets.extend(rules.filter_map(|rule| match &rule.answer {
            Answer::Transition(target) | Answer::LocalTransition(target) => Some(target),
            Answer::Unhandled | Answer::Handled | Answer::Defer => None,
        }));
    }

    targets
        .into_iter()
        .filter_map(|target: &Target| target.effect)
        .collect()
}
