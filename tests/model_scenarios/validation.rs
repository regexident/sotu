//! The model refuses a description that it cannot execute.

use crate::model::{
    Answer, Branch, Condition, Configuration, Data, Description, Destination, HistoryKind,
    Inconsistency, Model, Rule, Target, Vertex,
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
        entry_point: None,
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

// MARK: Choices

/// A description whose initial transition goes to the choice `Pick`, which lies
/// in the top region and returns the simple state `A`.
fn starting_at_a_choice() -> Description {
    Description::new(Target::vertex("Pick"))
        .with(Vertex::choice("Pick", [Branch::to(Target::vertex("A"))]))
        .with(Vertex::simple("A"))
}

#[test]
fn consistent_description_with_choices_in_both_kinds_of_region_is_accepted() {
    let branches = [
        Branch::to(Target::vertex("A"))
            .if_met(Condition::ANY.with_bits_set(1))
            .with_counter_at_least(2),
        Branch::to(Target::vertex("Pick")),
    ];
    let description = starting_at_a_choice()
        .with(Vertex::composite("C", Target::vertex("Inner")))
        .with(Vertex::choice("Inner", branches).inside("C"));

    assert_eq!(description.validate(), Ok(()));
}

#[test]
fn choice_with_an_entry_behavior_is_refused() {
    let description = starting_at_a_choice()
        .with(Vertex::choice("Odd", [Branch::to(Target::vertex("A"))]).with_entry());

    assert_eq!(
        description.validate(),
        Err(Inconsistency::ChoiceWithBehavior("Odd"))
    );
}

#[test]
fn choice_with_a_handler_is_refused() {
    let description = starting_at_a_choice().with(
        Vertex::choice("Odd", [Branch::to(Target::vertex("A"))]).on(Rule::always(Answer::Handled)),
    );

    assert_eq!(
        description.validate(),
        Err(Inconsistency::ChoiceWithBehavior("Odd"))
    );
}

#[test]
fn choice_without_a_branch_is_refused() {
    let description = starting_at_a_choice().with(Vertex::choice("Odd", []));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::ChoiceWithoutBranches("Odd"))
    );
}

#[test]
fn choice_whose_last_branch_can_fail_to_apply_is_refused() {
    let guarded = Branch::to(Target::vertex("A")).if_met(Condition::ANY.with_bits_set(1));
    let counted = Branch::to(Target::vertex("A")).with_counter_at_least(1);

    for last in [guarded, counted] {
        let description = starting_at_a_choice().with(Vertex::choice(
            "Odd",
            [Branch::to(Target::vertex("A")), last],
        ));

        assert_eq!(
            description.validate(),
            Err(Inconsistency::ChoiceWithoutDefault("Odd"))
        );
    }
}

#[test]
fn branch_that_names_a_vertex_that_does_not_exist_is_refused() {
    let description = starting_at_a_choice().with(Vertex::choice(
        "Odd",
        [Branch::to(Target::vertex("Missing"))],
    ));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::UnknownVertex {
            user: "Odd",
            name: "Missing"
        })
    );
}

#[test]
fn branch_that_gives_data_to_a_state_without_data_is_refused() {
    let description = starting_at_a_choice().with(Vertex::choice(
        "Odd",
        [Branch::to(Target::vertex("A").with_data(Data::Payload))],
    ));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::TargetData {
            user: "Odd",
            vertex: "A",
            expected: false
        })
    );
}

#[test]
fn choice_as_the_parent_of_a_vertex_is_refused() {
    let description = starting_at_a_choice().with(Vertex::simple("B").inside("Pick"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::ParentNotComposite {
            vertex: "B",
            parent: "Pick"
        })
    );
}

#[test]
fn branches_on_a_state_are_refused() {
    let state = Vertex {
        branches: vec![Branch::to(Target::vertex("A"))],
        ..Vertex::simple("B")
    };
    let description = starting_at_a_choice().with(state);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::BranchesOutsideChoice("B"))
    );
}

#[test]
fn local_transition_to_a_choice_of_the_answering_composite_state_is_accepted() {
    let local = Answer::LocalTransition(Target::vertex("Inner"));
    let description = Description::new(Target::vertex("A"))
        .with(Vertex::composite("C", Target::vertex("A")).on(Rule::always(local)))
        .with(Vertex::simple("A").inside("C"))
        .with(Vertex::choice("Inner", [Branch::to(Target::vertex("A"))]).inside("C"));

    assert_eq!(description.validate(), Ok(()));
}

#[test]
#[should_panic(expected = "the leaf `Pick` is a composite state or a choice")]
fn configuration_that_ends_in_a_choice_is_refused() {
    let mut model = Model::new(starting_at_a_choice());

    model.start_at(&Configuration::of(&["Pick"]));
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
fn history_of_a_simple_state_is_refused() {
    let simple = Vertex::simple("A").with_history(HistoryKind::Shallow, None);
    let description = Description::new(Target::vertex("A")).with(simple);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::HistoryOutsideComposite("A"))
    );
}

#[test]
fn default_history_target_outside_the_composite_state_is_refused() {
    let composite = Vertex::composite("C", Target::vertex("B"))
        .with_history(HistoryKind::Deep, Some(Target::vertex("A")));
    let description = starting_in_a()
        .with(composite)
        .with(Vertex::simple("B").inside("C"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::DefaultHistoryOutside {
            composite: "C",
            target: "A"
        })
    );
}

#[test]
fn default_history_target_that_names_no_vertex_is_refused() {
    let composite = Vertex::composite("C", Target::vertex("B"))
        .with_history(HistoryKind::Shallow, Some(Target::vertex("Missing")));
    let description = starting_in_a()
        .with(composite)
        .with(Vertex::simple("B").inside("C"));

    assert_eq!(
        description.validate(),
        Err(Inconsistency::UnknownVertex {
            user: "C",
            name: "Missing"
        })
    );
}

#[test]
fn default_history_target_must_carry_the_data_of_its_state() {
    let composite = Vertex::composite("C", Target::vertex("B"))
        .with_history(HistoryKind::Deep, Some(Target::vertex("D")));
    let description = starting_in_a()
        .with(composite)
        .with(Vertex::simple("B").inside("C"))
        .with(Vertex::simple("D").inside("C").with_data());

    assert_eq!(
        description.validate(),
        Err(Inconsistency::TargetData {
            user: "C",
            vertex: "D",
            expected: true
        })
    );
}

#[test]
fn composite_state_with_history_and_a_default_history_target_inside_it_is_accepted() {
    let default = Target::vertex("D").with_data(Data::Fixed(3));
    let composite = Vertex::composite("C", Target::vertex("B"))
        .with_history(HistoryKind::Shallow, Some(default));
    let description = starting_in_a()
        .with(composite)
        .with(Vertex::simple("B").inside("C"))
        .with(Vertex::simple("D").inside("C").with_data());

    assert_eq!(description.validate(), Ok(()));
}

/// A description with the composite state `C` that has the leaf `B`, and a
/// handler of `A` that answers `answer`.
fn with_answer_of_a(answer: Answer, history: bool) -> Description {
    let composite = Vertex::composite("C", Target::vertex("B"));
    let composite = match history {
        true => composite.with_history(HistoryKind::Deep, None),
        false => composite,
    };

    Description::new(Target::vertex("A"))
        .with(Vertex::simple("A").on(Rule::always(answer)))
        .with(composite)
        .with(Vertex::simple("B").inside("C"))
}

#[test]
fn history_target_of_a_composite_state_without_history_is_refused() {
    let answer = Answer::Transition(Target::history("C"));

    assert_eq!(
        with_answer_of_a(answer, false).validate(),
        Err(Inconsistency::HistoryTargetWithoutHistory {
            user: "A",
            composite: "C"
        })
    );
}

#[test]
fn history_target_of_a_simple_state_is_refused() {
    let answer = Answer::Transition(Target::history("B"));

    assert_eq!(
        with_answer_of_a(answer, true).validate(),
        Err(Inconsistency::HistoryTargetWithoutHistory {
            user: "A",
            composite: "B"
        })
    );
}

#[test]
fn history_target_that_names_no_vertex_is_refused() {
    let answer = Answer::Transition(Target::history("Missing"));

    assert_eq!(
        with_answer_of_a(answer, true).validate(),
        Err(Inconsistency::UnknownVertex {
            user: "A",
            name: "Missing"
        })
    );
}

#[test]
fn history_target_with_data_is_refused() {
    let answer = Answer::Transition(Target::history("C").with_data(Data::Fixed(1)));

    assert_eq!(
        with_answer_of_a(answer, true).validate(),
        Err(Inconsistency::TargetData {
            user: "A",
            vertex: "a history",
            expected: false
        })
    );
}

#[test]
fn history_target_of_a_composite_state_with_history_is_accepted() {
    let answer = Answer::Transition(Target::history("C"));

    assert_eq!(with_answer_of_a(answer, true).validate(), Ok(()));
}

#[test]
fn local_transition_of_a_composite_state_to_its_own_history_is_accepted() {
    let local = Answer::LocalTransition(Target::history("C"));
    let description = Description::new(Target::vertex("A"))
        .with(Vertex::simple("A"))
        .with(
            Vertex::composite("C", Target::vertex("B"))
                .with_history(HistoryKind::Deep, None)
                .on(Rule::always(local)),
        )
        .with(Vertex::simple("B").inside("C"));

    assert_eq!(description.validate(), Ok(()));
}

#[test]
fn local_transition_of_a_simple_state_to_a_history_is_refused() {
    let local = Answer::LocalTransition(Target::history("C"));

    assert_eq!(
        with_answer_of_a(local, true).validate(),
        Err(Inconsistency::IllFormedLocalTransition("A"))
    );
}

#[test]
fn initial_transition_to_the_history_of_its_own_composite_state_is_refused() {
    let composite =
        Vertex::composite("C", Target::history("C")).with_history(HistoryKind::Shallow, None);
    let description = starting_in_a().with(composite);

    assert_eq!(
        description.validate(),
        Err(Inconsistency::InitialTargetOutside {
            composite: "C",
            target: "C"
        })
    );
}

#[test]
#[should_panic(expected = "the parent `A` of `B` is not a composite state")]
fn model_reports_the_reason_when_it_refuses_a_description() {
    let _ = Model::new(starting_in_a().with(Vertex::simple("B").inside("A")));
}
