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

use crate::harness::{FAIL_SUBMACHINE_EXIT, Failing, Input, fails};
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
///
/// A leaf that is a submachine state has the configuration of its child inside,
/// drawn in the same way from the description of the child.
fn any_configuration(description: &Description) -> BoxedStrategy<Configuration> {
    let leaves: Vec<Name> = description
        .vertices
        .iter()
        .filter(|vertex| {
            matches!(
                vertex.kind,
                VertexKind::Simple | VertexKind::Final | VertexKind::Submachine
            )
        })
        .map(|vertex| vertex.name)
        .collect();
    let has_children = description
        .vertices
        .iter()
        .any(|vertex| vertex.kind == VertexKind::Submachine);
    let description = description.clone();
    let leaf = (proptest::sample::select(leaves), 0..4096_u32);

    if !has_children {
        return leaf
            .prop_map(move |(leaf, value)| {
                let data = description.vertex(leaf).data.then_some(value);

                configuration_of(&description, leaf, data)
            })
            .boxed();
    }

    leaf.prop_flat_map(move |(leaf, value)| {
        let vertex = description.vertex(leaf);
        let configuration = configuration_of(&description, leaf, vertex.data.then_some(value));

        match &vertex.child {
            None => Just(configuration).boxed(),
            Some(child) => any_configuration(&child.description)
                .prop_map(move |inside| Configuration {
                    inside: Some(Box::new(inside)),
                    ..configuration.clone()
                })
                .boxed(),
        }
    })
    .boxed()
}

/// Makes the model fail the calls that the failure flags `bits` select, in the
/// same way as the fixtures fail them.
///
/// The names of the states and of the effects of a machine and of its children
/// differ, so the flags select the calls of every machine at once, as they do
/// in the fixtures.
pub fn arm(model: &mut Model, description: &Description, bits: u32) {
    arm_states(model, description, bits);

    if fails(bits, CallKind::Effect, false) {
        for effect in effects(description) {
            model.arm(Call::effect(effect));
        }
    }
}

/// Makes the model fail the calls of the states of `description`, and of the
/// states of each child, that the failure flags `bits` select.
fn arm_states(model: &mut Model, description: &Description, bits: u32) {
    for vertex in &description.vertices {
        let composite = vertex.kind == VertexKind::Composite;
        let declared = [
            (
                CallKind::Event,
                matches!(
                    vertex.kind,
                    VertexKind::Simple | VertexKind::Composite | VertexKind::Submachine
                ),
            ),
            (CallKind::Entry, vertex.entry),
            (CallKind::Exit, vertex.exit),
            (CallKind::Completion, vertex.completion.is_some()),
            (CallKind::Choice, vertex.kind == VertexKind::Choice),
        ];

        for (kind, declared) in declared {
            let submachine_exit = vertex.kind == VertexKind::Submachine
                && kind == CallKind::Exit
                && bits & FAIL_SUBMACHINE_EXIT != 0;

            if declared && (submachine_exit || fails(bits, kind, composite)) {
                model.arm(Call::of(kind, vertex.name));
            }
        }

        if let Some(child) = &vertex.child {
            arm_states(model, &child.description, bits);
        }
    }
}

/// Returns the names of the effects that the description and the descriptions
/// of its children use.
fn effects(description: &Description) -> BTreeSet<Name> {
    let mut targets = vec![&description.initial];

    targets.extend(description.recovery.as_ref());
    targets.extend(description.entry_points.iter().map(|(_, target)| target));

    let mut names = BTreeSet::new();

    for vertex in &description.vertices {
        if let Some(child) = &vertex.child {
            names.extend(effects(&child.description));
        }

        let rules = vertex
            .handler
            .iter()
            .chain(vertex.completion.iter().flatten())
            .map(|rule| &rule.answer);

        targets.extend(vertex.initial.as_ref());
        targets.extend(
            vertex
                .history
                .as_ref()
                .and_then(|history| history.default.as_ref()),
        );
        targets.extend(vertex.branches.iter().map(|branch| &branch.target));
        targets.extend(vertex.replies.iter().map(|reply| &reply.target));
        targets.extend(rules.filter_map(|answer| match answer {
            Answer::Transition(target) | Answer::LocalTransition(target) => Some(target),
            Answer::Unhandled | Answer::Handled | Answer::Defer => None,
        }));
    }

    names.extend(
        targets
            .into_iter()
            .filter_map(|target: &Target| target.effect),
    );

    names
}

#[cfg(test)]
mod tests {
    use test_strategy::proptest;

    use super::*;
    use crate::composition::description::description;
    use crate::composition::{G_STEP, HOME};
    use crate::harness::{FAIL_EVENT, FAIL_EXIT};
    use crate::model::Event;

    fn inside_beta(child: &[&'static str]) -> Model {
        let mut model = Model::new(description(false));

        model.init();
        model.start_at(&Configuration::of(&["Beta"]).with_inside(Configuration::of(child)));

        model
    }

    #[test]
    fn effects_of_the_children_are_effects_of_the_parent_description() {
        assert_eq!(
            effects(&description(false)),
            BTreeSet::from([
                "Start",
                "GroupInitial",
                "Taken",
                "Left",
                "Completed",
                "GadgetStart",
                "RegionInitial",
                "Recovered",
                "MiniStart",
                "Entered",
                "Quit",
                "Bailed",
                "Picked",
                "Continued",
                "NestStart",
                "DepotInitial",
            ])
        );
    }

    #[test]
    fn flags_fail_the_calls_of_the_states_of_a_child() {
        let description = description(false);
        let mut model = inside_beta(&["Rest"]);

        arm(&mut model, &description, FAIL_EXIT);

        let step = model.handle(Event {
            kind: G_STEP,
            bits: FAIL_EXIT,
        });

        assert_eq!(
            step.result,
            Err(Failure::Execution {
                error: Call::exit("Rest"),
                recovered: true,
            })
        );
    }

    #[test]
    fn flags_fail_the_handler_of_a_submachine_state() {
        let description = description(false);
        let mut model = inside_beta(&["Rest"]);

        arm(&mut model, &description, FAIL_EVENT);

        let step = model.handle(Event {
            kind: HOME,
            bits: FAIL_EVENT,
        });

        assert_eq!(
            step.result,
            Err(Failure::Selection {
                error: Call::event("Beta"),
                event: Event {
                    kind: HOME,
                    bits: FAIL_EVENT,
                },
            })
        );
    }

    #[proptest]
    fn configuration_in_a_submachine_state_has_the_configuration_of_a_child_inside(
        #[strategy(any_configuration(&description(false)))] configuration: Configuration,
    ) {
        let leaf = configuration.active.last().map(|active| active.name);
        let child = matches!(
            leaf,
            Some("Alpha" | "Beta" | "Gamma" | "Delta" | "Epsilon" | "Zeta")
        );
        let mut model = Model::new(description(false));

        model.start_at(&configuration);

        prop_assert_eq!(configuration.inside.is_some(), child);
        prop_assert_eq!(model.configuration(), Some(&configuration));
    }
}
