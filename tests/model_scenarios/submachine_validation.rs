//! The model refuses a description with a submachine state that it cannot
//! execute.

use crate::model::{
    Answer, Branch, Condition, Description, HistoryKind, Inconsistency, Rule, Target, Vertex,
};

/// A child whose initial transition goes to the simple state `Inner`.
fn inner() -> Description {
    Description::new(Target::vertex("Inner")).with(Vertex::simple("Inner"))
}

/// A parent whose initial transition goes to the submachine state `Sub`, which
/// runs `child`.
fn parent_of(child: Description) -> Description {
    Description::new(Target::vertex("Sub")).with(Vertex::submachine("Sub", child, [0]))
}

#[test]
fn a_submachine_state_with_a_valid_child_is_accepted() {
    assert_eq!(parent_of(inner()).validate(), Ok(()));
}

#[test]
fn a_submachine_state_without_a_child_is_refused() {
    let mut sub = Vertex::submachine("Sub", inner(), []);

    sub.child = None;

    let description = Description::new(Target::vertex("Sub")).with(sub);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::ChildMismatch("Sub"))
    );
}

#[test]
fn a_vertex_that_is_no_submachine_state_and_has_a_child_is_refused() {
    let mut simple = Vertex::simple("A");

    simple.child = Vertex::submachine("Sub", inner(), []).child;

    let description = Description::new(Target::vertex("A")).with(simple);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::ChildMismatch("A"))
    );
}

#[test]
fn a_submachine_state_with_an_initial_transition_is_refused() {
    let mut sub = Vertex::submachine("Sub", inner(), []);

    sub.initial = Some(Target::vertex("Sub"));

    let description = Description::new(Target::vertex("Sub")).with(sub);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::InitialOutsideComposite("Sub"))
    );
}

#[test]
fn a_submachine_state_with_data_is_refused() {
    let description = Description::new(Target::vertex("Sub"))
        .with(Vertex::submachine("Sub", inner(), []).with_data());

    assert_eq!(
        description.validate(),
        Err(Inconsistency::DataOutsideSimpleState("Sub"))
    );
}

#[test]
fn a_child_that_the_model_cannot_execute_is_refused_with_the_reason() {
    let child = inner().with(Vertex::simple("Inner"));

    assert_eq!(
        parent_of(child).validate(),
        Err(Inconsistency::DuplicateName("Inner"))
    );
}

#[test]
fn a_target_that_names_a_vertex_of_the_child_is_refused() {
    let description =
        Description::new(Target::vertex("Inner")).with(Vertex::submachine("Sub", inner(), []));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::UnknownVertex {
            user: "the machine",
            name: "Inner"
        })
    );
}

#[test]
fn a_local_transition_of_a_submachine_state_is_refused() {
    let rule = Rule::always(Answer::LocalTransition(Target::vertex("Sub")));
    let description = Description::new(Target::vertex("Sub"))
        .with(Vertex::submachine("Sub", inner(), []).on(rule));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::IllFormedLocalTransition("Sub"))
    );
}

#[test]
fn a_child_with_a_transition_to_an_exit_point_is_refused_whichever_function_names_it() {
    let exit = Target::exit("Out");
    let handler = Rule::always(Answer::Transition(exit));
    let children = [
        // The initial transition of the child.
        Description::new(exit).with(Vertex::simple("Inner")),
        // A handler.
        Description::new(Target::vertex("Inner")).with(Vertex::simple("Inner").on(handler)),
        // A completion function.
        Description::new(Target::vertex("Inner"))
            .with(Vertex::simple("Inner").with_completion([handler])),
        // The initial transition of a composite state.
        Description::new(Target::vertex("Wing"))
            .with(Vertex::composite("Wing", exit))
            .with(Vertex::simple("Inner").inside("Wing")),
        // The default history target of a composite state.
        Description::new(Target::vertex("Wing"))
            .with(
                Vertex::composite("Wing", Target::vertex("Inner"))
                    .with_history(HistoryKind::Shallow, Some(exit)),
            )
            .with(Vertex::simple("Inner").inside("Wing")),
        // A choice.
        Description::new(Target::vertex("Pick")).with(Vertex::choice("Pick", [Branch::to(exit)])),
        // The recovery function.
        inner().with_recovery(exit),
    ];

    for child in children {
        assert_eq!(
            parent_of(child).validate(),
            Err(Inconsistency::ExitPointInChild("Sub"))
        );
    }
}

#[test]
fn a_child_with_a_transition_to_terminate_is_accepted() {
    let child =
        Description::new(Target::vertex("Inner")).with(Vertex::simple("Inner").on(Rule::if_met(
            Condition::of_kind(1),
            Answer::Transition(Target::terminate()),
        )));

    assert_eq!(parent_of(child).validate(), Ok(()));
}

// MARK: Entry points

/// A child that has the entry point `Deep`, which goes to `Inner`.
fn entered() -> Description {
    inner().with_entry_point("Deep", Target::vertex("Inner"))
}

/// A parent that enters its submachine state `Sub` through the entry point
/// `entry_point`.
fn entering(entry_point: &'static str) -> Description {
    Description::new(Target::vertex("Sub").via(entry_point)).with(Vertex::submachine(
        "Sub",
        entered(),
        [0],
    ))
}

#[test]
fn a_target_through_an_entry_point_of_the_child_is_accepted() {
    assert_eq!(entering("Deep").validate(), Ok(()));
}

#[test]
fn a_target_through_an_entry_point_that_the_child_lacks_is_refused() {
    assert_eq!(
        entering("Shallow").validate(),
        Err(Inconsistency::UnknownEntryPoint {
            user: "the machine",
            state: "Sub",
            entry_point: "Shallow",
        })
    );
}

#[test]
fn an_entry_point_on_a_target_that_is_no_submachine_state_is_refused() {
    let targets = [
        (Target::vertex("Plain").via("Deep"), "Plain"),
        (Target::history("Wing").via("Deep"), "a history"),
        (Target::terminate().via("Deep"), "a pseudostate"),
    ];

    for (target, vertex) in targets {
        let description = Description::new(target)
            .with(Vertex::simple("Plain"))
            .with(
                Vertex::composite("Wing", Target::vertex("Spare"))
                    .with_history(HistoryKind::Shallow, None),
            )
            .with(Vertex::simple("Spare").inside("Wing"));

        assert_eq!(
            description.validate(),
            Err(Inconsistency::EntryPointOutsideSubmachine {
                user: "the machine",
                vertex,
            })
        );
    }
}

#[test]
fn two_entry_points_with_one_name_are_refused() {
    let child = entered().with_entry_point("Deep", Target::vertex("Inner"));

    assert_eq!(
        parent_of(child).validate(),
        Err(Inconsistency::DuplicateEntryPoint("Deep"))
    );
}

#[test]
fn an_entry_point_to_an_exit_point_is_refused() {
    let child = inner().with_entry_point("Deep", Target::exit("Out"));

    assert_eq!(
        parent_of(child).validate(),
        Err(Inconsistency::EntryPointToExitPoint("Deep"))
    );
}

#[test]
fn an_entry_point_to_terminate_is_accepted() {
    let child = inner().with_entry_point("Deep", Target::terminate());

    assert_eq!(parent_of(child).validate(), Ok(()));
}

#[test]
fn an_entry_point_to_a_vertex_that_the_child_lacks_is_refused() {
    let child = inner().with_entry_point("Deep", Target::vertex("Missing"));

    assert_eq!(
        parent_of(child).validate(),
        Err(Inconsistency::UnknownVertex {
            user: "an entry point",
            name: "Missing",
        })
    );
}
