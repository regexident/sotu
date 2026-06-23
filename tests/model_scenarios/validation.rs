//! The model refuses a description that it cannot execute.

use crate::model::{
    Answer, Data, Description, Destination, Inconsistency, Model, Rule, Target, Vertex,
};

/// A description whose initial transition goes to the simple state `A`.
fn starting_in_a() -> Description {
    Description::new(Target::vertex("A")).with(Vertex::simple("A"))
}

#[test]
fn consistent_description_with_a_composite_state_and_a_final_state_is_accepted() {
    let initial = Target::vertex("B").with_data(Data::Fixed(1));
    let description = Description::new(Target::vertex("C"))
        .with(Vertex::composite("C", initial))
        .with(Vertex::simple("B").inside("C").with_data())
        .with(Vertex::final_state("F").inside("C"));

    assert_eq!(description.validate(), Ok(()));
}

#[test]
fn initial_transition_to_a_vertex_that_does_not_exist_is_refused() {
    let description = Description::new(Target::vertex("Missing"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::UnknownVertex {
            user: "the machine",
            name: "Missing"
        })
    );
}

#[test]
fn parent_that_is_not_a_composite_state_is_refused() {
    let description = starting_in_a().with(Vertex::simple("B").inside("A"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::ParentNotComposite {
            vertex: "B",
            parent: "A"
        })
    );
}

#[test]
fn parent_that_does_not_exist_is_refused() {
    let description = starting_in_a().with(Vertex::simple("B").inside("Missing"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::UnknownVertex {
            user: "B",
            name: "Missing"
        })
    );
}

#[test]
fn composite_state_without_an_initial_transition_is_refused() {
    let mut composite = Vertex::composite("C", Target::vertex("A"));
    composite.initial = None;
    let description = starting_in_a().with(composite);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::MissingInitial("C"))
    );
}

#[test]
fn initial_transition_to_a_state_outside_the_composite_state_is_refused() {
    let description = starting_in_a().with(Vertex::composite("C", Target::vertex("A")));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::InitialTargetOutside {
            composite: "C",
            target: "A"
        })
    );
}

#[test]
fn two_vertices_with_one_name_are_refused() {
    let description = starting_in_a().with(Vertex::simple("A"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::DuplicateName("A"))
    );
}

#[test]
fn parents_that_form_a_cycle_are_refused() {
    let description = starting_in_a()
        .with(Vertex::composite("C", Target::vertex("D")).inside("D"))
        .with(Vertex::composite("D", Target::vertex("C")).inside("C"));

    assert_eq!(description.validate(), Err(Inconsistency::ParentCycle("C")));
}

#[test]
fn final_state_with_an_entry_behavior_is_refused() {
    let description = starting_in_a().with(Vertex::final_state("F").with_entry());

    assert_eq!(
        description.validate(),
        Err(Inconsistency::FinalStateWithBehavior("F"))
    );
}

#[test]
fn local_transition_of_a_simple_state_is_refused() {
    let local = Answer::LocalTransition(Target::vertex("A"));
    let description =
        Description::new(Target::vertex("A")).with(Vertex::simple("A").on(Rule::always(local)));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::IllFormedLocalTransition("A"))
    );
}

#[test]
fn local_transition_to_the_composite_state_itself_is_refused() {
    let local = Answer::LocalTransition(Target::vertex("C"));
    let description = Description::new(Target::vertex("C"))
        .with(Vertex::composite("C", Target::vertex("A")).on(Rule::always(local)))
        .with(Vertex::simple("A").inside("C"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::IllFormedLocalTransition("C"))
    );
}

#[test]
fn completion_function_that_answers_handled_is_refused() {
    let description = Description::new(Target::vertex("A"))
        .with(Vertex::simple("A").with_completion([Rule::always(Answer::Handled)]));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::IllFormedCompletion("A"))
    );
}

#[test]
fn target_that_carries_data_for_a_state_without_data_is_refused() {
    let description =
        Description::new(Target::vertex("A").with_data(Data::Fixed(1))).with(Vertex::simple("A"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::TargetData {
            user: "the machine",
            vertex: "A",
            expected: false
        })
    );
}

#[test]
fn target_without_data_for_a_state_with_data_is_refused() {
    let description = Description::new(Target::vertex("A")).with(Vertex::simple("A").with_data());

    assert_eq!(
        description.validate(),
        Err(Inconsistency::TargetData {
            user: "the machine",
            vertex: "A",
            expected: true
        })
    );
}

#[test]
fn transition_to_an_exit_point_with_data_is_refused() {
    let exit = Target {
        destination: Destination::Exit("Leave"),
        effect: None,
        data: Some(Data::Payload),
    };
    let description = Description::new(exit);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::TargetData {
            user: "the machine",
            vertex: "a pseudostate",
            expected: false
        })
    );
}

#[test]
fn initial_transition_of_a_simple_state_is_refused() {
    let mut simple = Vertex::simple("A");
    simple.initial = Some(Target::vertex("A"));
    let description = Description::new(Target::vertex("A")).with(simple);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::InitialOutsideComposite("A"))
    );
}

#[test]
fn data_of_a_composite_state_is_refused() {
    let description = Description::new(Target::vertex("C"))
        .with(Vertex::composite("C", Target::vertex("A")).with_data())
        .with(Vertex::simple("A").inside("C"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::DataOutsideSimpleState("C"))
    );
}

#[test]
fn data_bump_in_a_state_without_data_is_refused() {
    let rule = Rule::always(Answer::Handled).bumping(1);
    let description = Description::new(Target::vertex("A")).with(Vertex::simple("A").on(rule));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::BumpWithoutEffect("A"))
    );
}

#[test]
fn data_bump_in_an_unhandled_answer_is_refused() {
    let rule = Rule::always(Answer::Unhandled).bumping(1);
    let description = Description::new(Target::vertex("A").with_data(Data::Fixed(1)))
        .with(Vertex::simple("A").with_data().on(rule));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::BumpWithoutEffect("A"))
    );
}

#[test]
fn data_bump_in_a_handled_answer_of_a_state_with_data_is_accepted() {
    let rule = Rule::always(Answer::Handled).bumping(1);
    let description = Description::new(Target::vertex("A").with_data(Data::Fixed(1)))
        .with(Vertex::simple("A").with_data().on(rule));

    assert_eq!(description.validate(), Ok(()));
}

#[test]
#[should_panic(expected = "the parent `A` of `B` is not a composite state")]
fn model_reports_the_reason_when_it_refuses_a_description() {
    let _ = Model::new(starting_in_a().with(Vertex::simple("B").inside("A")));
}
