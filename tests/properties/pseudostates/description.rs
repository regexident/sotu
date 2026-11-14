//! The description of the `pseudostates` fixture for the model.

use super::{
    AGAIN, BACK, BEGIN, DIG, END, ENTER, HOLD, LOCAL, MIX, PARK, RECALL, SEAL, SHED, SPLIT, SWAP,
    WARM,
};
use crate::harness::{GUARD_A, GUARD_B, GUARD_C, GUARD_D};
use crate::model::{
    Answer, Branch, Condition, Counting, Data, Description, HistoryKind, Rule, Target, Vertex,
};

fn go(name: &'static str, effect: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(effect))
}

fn go_plain(name: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name))
}

/// The answer of a state that goes to the history of `composite` with the
/// effect `Taken`.
fn recall(composite: &'static str) -> Answer {
    Answer::Transition(Target::history(composite).with_effect("Taken"))
}

fn with_guard(guard: u32) -> Condition {
    Condition::ANY.with_bits_set(guard)
}

/// Returns the description of the machine.
pub fn description() -> Description {
    Description::new(Target::vertex("Idle").with_effect("Begin"))
        .with_counting("Begin", Counting::Clear)
        .with_counting("Tick", Counting::Add(1))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(BEGIN, go("Route", "Tick")))
                .on(Rule::on_kind(
                    ENTER,
                    Answer::Transition(
                        Target::vertex("Heating")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    ),
                ))
                .on(Rule::on_kind(WARM, go("Warm", "Taken")))
                .on(Rule::on_kind(HOLD, Answer::Defer))
                .on(Rule::on_kind(END, go_plain("Over")))
                .on(Rule::if_met(
                    Condition::of_kind(RECALL).with_bits_set(GUARD_A),
                    recall("Warm"),
                ))
                .on(Rule::if_met(
                    Condition::of_kind(RECALL).with_bits_set(GUARD_B),
                    recall("Shed"),
                ))
                .on(Rule::if_met(
                    Condition::of_kind(RECALL).with_bits_set(GUARD_C),
                    recall("Bin"),
                ))
                .on(Rule::on_kind(RECALL, recall("Plant")))
                .on(Rule::if_met(
                    Condition::of_kind(SHED).with_bits_set(GUARD_A),
                    Answer::Transition(
                        Target::vertex("Parcel")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    ),
                ))
                .on(Rule::on_kind(SHED, go("Shed", "Taken"))),
        )
        .with(Vertex::final_state("Over"))
        .with(
            Vertex::composite("Plant", Target::vertex("Seed").with_effect("PlantInitial"))
                .with_history(HistoryKind::Shallow, None)
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(with_guard(GUARD_B), go("Idle", "Completed"))])
                .on(Rule::on_kind(HOLD, Answer::Defer))
                .on(Rule::on_kind(PARK, go("Idle", "Taken")))
                .on(Rule::on_kind(
                    LOCAL,
                    Answer::LocalTransition(Target::vertex("Split").with_effect("Tick")),
                ))
                .on(Rule::on_kind(AGAIN, go("Seed", "Tick")))
                .on(Rule::on_kind(
                    BACK,
                    Answer::LocalTransition(Target::history("Plant").with_effect("Taken")),
                )),
        )
        .with(
            Vertex::composite(
                "Warm",
                Target::vertex("Heating")
                    .with_data(Data::Fixed(1))
                    .with_effect("WarmInitial"),
            )
            .inside("Plant")
            .with_history(
                HistoryKind::Deep,
                Some(
                    Target::vertex("Heating")
                        .with_data(Data::Fixed(2))
                        .with_effect("Taken"),
                ),
            )
            .with_entry()
            .with_exit()
            .on(Rule::on_kind(PARK, Answer::Defer))
            .on(Rule::on_kind(
                LOCAL,
                Answer::LocalTransition(Target::vertex("Mix").with_effect("Taken")),
            )),
        )
        .with(
            Vertex::simple("Heating")
                .inside("Warm")
                .with_data()
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(SWAP, go("Cooling", "Taken")))
                .on(Rule::on_kind(SPLIT, go("Split", "Tick")))
                .on(Rule::on_kind(PARK, Answer::Defer))
                .on(Rule::on_kind(BACK, recall("Warm")))
                .on(Rule::on_kind(
                    END,
                    Answer::Transition(Target::terminate().with_effect("Taken")),
                )),
        )
        .with(
            Vertex::simple("Cooling")
                .inside("Warm")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(
                    SWAP,
                    Answer::Transition(
                        Target::vertex("Heating")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    ),
                ))
                .on(Rule::on_kind(MIX, go("Mix", "Tick")))
                .on(Rule::on_kind(BACK, recall("Warm")))
                .on(Rule::on_kind(HOLD, Answer::Handled))
                .on(Rule::on_kind(
                    END,
                    Answer::Transition(Target::exit("Out").with_effect("Taken")),
                )),
        )
        .with(
            Vertex::simple("Rest")
                .inside("Plant")
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(with_guard(GUARD_D), go("Split", "Tick"))])
                .on(Rule::on_kind(SPLIT, go("Split", "Tick")))
                .on(Rule::on_kind(SEAL, go_plain("Spent")))
                .on(Rule::on_kind(DIG, go("Pit", "Taken"))),
        )
        .with(Vertex::final_state("Spent").inside("Plant"))
        .with(
            Vertex::composite("Pit", Target::vertex("Fork"))
                .inside("Plant")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(DIG, go("Rest", "Taken"))),
        )
        .with(
            Vertex::simple("Hole")
                .inside("Pit")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(SPLIT, go("Split", "Tick"))),
        )
        .with(
            Vertex::composite("Shed", Target::vertex("Bin").with_effect("ShedInitial"))
                .with_history(HistoryKind::Deep, None)
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(PARK, go("Idle", "Taken")))
                .on(Rule::on_kind(AGAIN, recall("Shed"))),
        )
        .with(
            Vertex::composite("Bin", Target::vertex("Sack").with_effect("BinInitial"))
                .inside("Shed")
                .with_history(HistoryKind::Shallow, Some(Target::vertex("Sack")))
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(
                    LOCAL,
                    Answer::LocalTransition(Target::history("Bin").with_effect("Taken")),
                )),
        )
        .with(
            Vertex::simple("Parcel")
                .inside("Bin")
                .with_data()
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(SWAP, go("Sack", "Taken")))
                .on(Rule::on_kind(HOLD, Answer::Handled).bumping(1))
                .on(Rule::on_kind(SEAL, go_plain("Lid")))
                .on(Rule::on_kind(BACK, recall("Bin"))),
        )
        .with(
            Vertex::simple("Sack")
                .inside("Bin")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(
                    SWAP,
                    Answer::Transition(
                        Target::vertex("Parcel")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    ),
                ))
                .on(Rule::on_kind(SEAL, go_plain("Lid")))
                .on(Rule::on_kind(BACK, recall("Shed"))),
        )
        .with(Vertex::final_state("Lid").inside("Bin"))
        .with(Vertex::choice(
            "Route",
            [
                Branch::to(
                    Target::vertex("Heating")
                        .with_data(Data::Payload)
                        .with_effect("Taken"),
                )
                .with_counter_at_least(2),
                Branch::to(Target::vertex("Warm").with_effect("Taken")).if_met(with_guard(GUARD_A)),
                Branch::to(Target::vertex("Seed").with_effect("Taken")).if_met(with_guard(GUARD_B)),
                Branch::to(Target::vertex("Plant").with_effect("Tick")),
            ],
        ))
        .with(
            Vertex::choice(
                "Seed",
                [
                    Branch::to(Target::vertex("Mix").with_effect("Taken"))
                        .if_met(with_guard(GUARD_B)),
                    Branch::to(Target::vertex("Rest").with_effect("Tick")).with_counter_at_least(1),
                    Branch::to(Target::vertex("Warm").with_effect("Taken")),
                ],
            )
            .inside("Plant"),
        )
        .with(
            Vertex::choice(
                "Fork",
                [
                    Branch::to(Target::vertex("Idle").with_effect("Taken"))
                        .if_met(with_guard(GUARD_A)),
                    Branch::to(Target::vertex("Rest").with_effect("Tick"))
                        .if_met(with_guard(GUARD_B)),
                    Branch::to(Target::vertex("Hole").with_effect("Taken")),
                ],
            )
            .inside("Pit"),
        )
        .with(
            Vertex::choice(
                "Mix",
                [
                    Branch::to(Target::vertex("Split").with_effect("Taken"))
                        .if_met(with_guard(GUARD_D)),
                    Branch::to(Target::vertex("Rest").with_effect("Tick"))
                        .if_met(Condition::ANY.with_bits_clear(GUARD_C))
                        .with_counter_at_least(3),
                    Branch::to(
                        Target::vertex("Heating")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    )
                    .if_met(with_guard(GUARD_A)),
                    Branch::to(Target::vertex("Cooling").with_effect("Taken")),
                ],
            )
            .inside("Warm"),
        )
        .with(
            Vertex::choice(
                "Split",
                [
                    Branch::to(Target::vertex("Idle").with_effect("Taken"))
                        .if_met(with_guard(GUARD_D)),
                    Branch::to(Target::exit("Out").with_effect("Taken")).with_counter_at_least(4),
                    Branch::to(Target::terminate().with_effect("Taken"))
                        .if_met(with_guard(GUARD_A)),
                    Branch::to(Target::vertex("Cooling").with_effect("Tick")),
                ],
            )
            .inside("Plant"),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        Active, Call, Configuration, Event, Failure, Model, Response, Step, Termination,
    };

    fn started() -> Model {
        let mut model = Model::new(description());
        let step = model.init();

        assert_eq!(step.result, Ok(()));
        assert_eq!(step.trace, [Call::effect("Begin"), Call::entry("Idle")]);

        model
    }

    fn send(model: &mut Model, kind: u32, bits: u32) -> Step<Response, Failure> {
        model.handle(Event { kind, bits })
    }

    /// The trace of `BEGIN` without guard bits when the counter is zero: the
    /// route ends in `Plant`, whose initial transition goes to the choice
    /// `Seed`, which sees the counter at two and goes to `Rest`.
    fn begin_from_a_clear_counter() -> Vec<Call> {
        vec![
            Call::event("Idle"),
            Call::exit("Idle"),
            Call::effect("Tick"),
            Call::choice("Route"),
            Call::effect("Tick"),
            Call::entry("Plant"),
            Call::effect("PlantInitial"),
            Call::choice("Seed"),
            Call::effect("Tick"),
            Call::entry("Rest"),
            Call::completion("Rest"),
        ]
    }

    #[test]
    fn begin_goes_through_the_route_and_the_seed_down_to_rest() {
        let mut model = started();

        let step = send(&mut model, BEGIN, 0);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(step.trace, begin_from_a_clear_counter());
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Plant", "Rest"]))
        );
    }

    #[test]
    fn reset_clears_the_counter_that_the_effects_raised() {
        let mut model = started();

        send(&mut model, BEGIN, 0);
        send(&mut model, PARK, 0);

        // The counter is three now, so the route would go to `Heating`.
        let reset = model.reset();

        assert_eq!(reset.result, Ok(()));
        assert_eq!(reset.trace, [Call::effect("Begin"), Call::entry("Idle")]);

        let step = send(&mut model, BEGIN, 0);

        assert_eq!(step.trace, begin_from_a_clear_counter());
    }

    #[test]
    fn route_enters_heating_below_two_composite_states_when_the_counter_is_high() {
        let mut model = started();

        send(&mut model, BEGIN, 0);
        send(&mut model, PARK, 0);

        // The counter is three, and the route adds one.
        let step = send(&mut model, BEGIN, GUARD_A);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Tick"),
                Call::choice("Route"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::entry("Warm"),
                Call::entry("Heating").with_data(GUARD_A),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration {
                active: vec![
                    Active::new("Plant"),
                    Active::new("Warm"),
                    Active::new("Heating").with_data(GUARD_A),
                ],
                inside: None,
            })
        );
    }

    #[test]
    fn enter_goes_to_a_leaf_below_two_composite_states_without_their_initial_transitions() {
        let mut model = started();

        let step = send(&mut model, ENTER, GUARD_C);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::entry("Warm"),
                Call::entry("Heating").with_data(GUARD_C),
            ]
        );
    }

    #[test]
    fn warm_enters_the_nested_composite_state_and_runs_its_initial_transition() {
        let mut model = started();

        let step = send(&mut model, WARM, 0);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::entry("Warm"),
                Call::effect("WarmInitial"),
                Call::entry("Heating").with_data(1),
            ]
        );
    }

    /// Starts the machine and brings it to `Cooling` with the counter at zero:
    /// `Heating` is entered with the data zero, and neither its entry nor the
    /// swap to `Cooling` changes the counter.
    fn cooling() -> Model {
        let mut model = started();

        send(&mut model, ENTER, 0);
        send(&mut model, SWAP, 0);

        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Plant", "Warm", "Cooling"]))
        );

        model
    }

    #[test]
    fn mix_chains_into_split_and_leaves_both_composite_states_before_each_effect() {
        let mut model = cooling();

        let step = send(&mut model, MIX, GUARD_D);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Cooling"),
                Call::exit("Cooling"),
                Call::effect("Tick"),
                Call::choice("Mix"),
                Call::exit("Warm"),
                Call::effect("Taken"),
                Call::choice("Split"),
                Call::exit("Plant"),
                Call::effect("Taken"),
                Call::entry("Idle"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Idle"]))
        );
    }

    #[test]
    fn mix_without_a_guard_stays_inside_warm() {
        let mut model = cooling();

        let step = send(&mut model, MIX, 0);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Cooling"),
                Call::exit("Cooling"),
                Call::effect("Tick"),
                Call::choice("Mix"),
                Call::effect("Taken"),
                Call::entry("Cooling"),
            ]
        );
    }

    #[test]
    fn leaf_and_composite_states_defer_and_the_leaf_answer_wins_over_them() {
        let mut model = started();

        // `Idle` defers `HOLD`.
        let step = send(&mut model, HOLD, 0);

        assert_eq!(
            step.result,
            Ok(Response::Deferred(Event {
                kind: HOLD,
                bits: 0
            }))
        );
        assert_eq!(step.trace, [Call::event("Idle")]);

        // `Heating` and `Warm` have no answer to `HOLD`, and `Plant` defers it.
        send(&mut model, ENTER, 0);

        let step = send(&mut model, HOLD, 0);

        assert_eq!(
            step.result,
            Ok(Response::Deferred(Event {
                kind: HOLD,
                bits: 0
            }))
        );
        assert_eq!(
            step.trace,
            [
                Call::event("Heating").with_data(0),
                Call::event("Warm"),
                Call::event("Plant"),
            ]
        );

        // `Heating` defers `PARK`, which `Plant` would answer with a transition.
        let step = send(&mut model, PARK, 0);

        assert_eq!(
            step.result,
            Ok(Response::Deferred(Event {
                kind: PARK,
                bits: 0
            }))
        );
        assert_eq!(step.trace, [Call::event("Heating").with_data(0)]);
        assert_eq!(
            model.configuration().map(Configuration::names),
            Some(vec!["Plant", "Warm", "Heating"])
        );
    }

    #[test]
    fn cooling_consumes_hold_and_warm_defers_park_before_plant_can_leave() {
        let mut model = cooling();

        let consumed = send(&mut model, HOLD, 0);

        assert_eq!(consumed.result, Ok(Response::Consumed));
        assert_eq!(consumed.trace, [Call::event("Cooling")]);

        let deferred = send(&mut model, PARK, 0);

        assert_eq!(
            deferred.result,
            Ok(Response::Deferred(Event {
                kind: PARK,
                bits: 0
            }))
        );
        assert_eq!(
            deferred.trace,
            [Call::event("Cooling"), Call::event("Warm")]
        );
    }

    #[test]
    fn plant_leaves_for_idle_on_park_when_no_substate_defers() {
        let mut model = started();

        send(&mut model, BEGIN, 0);

        let step = send(&mut model, PARK, 0);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Rest"),
                Call::event("Plant"),
                Call::exit("Rest"),
                Call::exit("Plant"),
                Call::effect("Taken"),
                Call::entry("Idle"),
            ]
        );
    }

    #[test]
    fn heating_ends_the_machine_with_terminate_and_cooling_leaves_through_the_exit_point() {
        let mut model = started();

        send(&mut model, ENTER, 0);

        let terminated = send(&mut model, END, 0);

        assert_eq!(terminated.result, Ok(Response::Terminated));
        assert_eq!(
            terminated.trace,
            [
                Call::event("Heating").with_data(0),
                Call::effect("Taken"),
                Call::dropped("Heating", 0),
            ]
        );
        assert_eq!(model.termination(), Some(Termination::Terminated));

        let mut model = cooling();

        let exited = send(&mut model, END, 0);

        assert_eq!(exited.result, Ok(Response::Terminated));
        assert_eq!(
            exited.trace,
            [
                Call::event("Cooling"),
                Call::exit("Cooling"),
                Call::exit("Warm"),
                Call::exit("Plant"),
                Call::effect("Taken"),
            ]
        );
        assert_eq!(model.termination(), Some(Termination::Exited("Out")));
    }

    #[test]
    fn failing_choice_function_poisons_the_machine() {
        let mut model = started();

        model.arm(Call::choice("Route"));

        let step = send(&mut model, BEGIN, 0);

        assert_eq!(
            step.result,
            Err(Failure::Execution {
                error: Call::choice("Route"),
                recovered: false
            })
        );
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Tick"),
                Call::choice("Route"),
            ]
        );
        assert!(model.is_poisoned());
    }

    // MARK: History

    #[test]
    fn recall_of_warm_that_never_exited_enters_its_default_history_target_with_data() {
        let mut model = started();

        let step = send(&mut model, RECALL, GUARD_A);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::entry("Warm"),
                Call::effect("Taken"),
                Call::entry("Heating").with_data(2),
            ]
        );
    }

    #[test]
    fn recall_of_plant_that_never_exited_runs_its_initial_transition() {
        let mut model = started();

        let step = send(&mut model, RECALL, 0);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::effect("PlantInitial"),
                Call::choice("Seed"),
                Call::effect("Taken"),
                Call::entry("Warm"),
                Call::effect("WarmInitial"),
                Call::entry("Heating").with_data(1),
            ]
        );
    }

    #[test]
    fn recall_of_warm_restores_the_leaf_that_a_choice_chain_left() {
        let mut model = started();

        send(&mut model, ENTER, 0);
        send(&mut model, SWAP, 0);

        // `Cooling` goes through `Mix` and `Split` to `Idle`. Both composite
        // states record `Cooling`, although they exit after the exit of the leaf.
        let left = send(&mut model, MIX, GUARD_D);

        assert_eq!(left.result, Ok(Response::Transitioned));
        assert_eq!(
            left.trace,
            [
                Call::event("Cooling"),
                Call::exit("Cooling"),
                Call::effect("Tick"),
                Call::choice("Mix"),
                Call::exit("Warm"),
                Call::effect("Taken"),
                Call::choice("Split"),
                Call::exit("Plant"),
                Call::effect("Taken"),
                Call::entry("Idle"),
            ]
        );

        let step = send(&mut model, RECALL, GUARD_A);

        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::entry("Warm"),
                Call::entry("Cooling"),
            ]
        );
    }

    #[test]
    fn recall_of_warm_restores_the_data_of_the_leaf_that_dropped_before_the_choice() {
        let mut model = started();

        send(&mut model, ENTER, 5);

        // The step recorded the leaf in `Warm` and `Plant` before the exit
        // behavior of the leaf ran. The data of the leaf drops right after this
        // exit behavior, before the exit of `Warm` and the choice `Split`.
        let left = send(&mut model, SPLIT, GUARD_D);

        assert_eq!(left.result, Ok(Response::Transitioned));
        assert_eq!(
            left.trace,
            [
                Call::event("Heating").with_data(5),
                Call::exit("Heating").with_data(5),
                Call::dropped("Heating", 5),
                Call::exit("Warm"),
                Call::effect("Tick"),
                Call::choice("Split"),
                Call::exit("Plant"),
                Call::effect("Taken"),
                Call::entry("Idle"),
            ]
        );

        let step = send(&mut model, RECALL, GUARD_A);

        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::entry("Warm"),
                Call::entry("Heating").with_data(5),
            ]
        );
    }

    #[test]
    fn shed_that_never_exited_enters_bin_and_sack_by_their_initial_transitions() {
        let mut model = started();

        let step = send(&mut model, SHED, 0);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Shed"),
                Call::effect("ShedInitial"),
                Call::entry("Bin"),
                Call::effect("BinInitial"),
                Call::entry("Sack"),
            ]
        );
    }

    #[test]
    fn recall_of_bin_restores_the_data_that_a_handler_changed_before_the_exit() {
        let mut model = started();

        send(&mut model, SHED, GUARD_A);
        send(&mut model, HOLD, 0);

        let left = send(&mut model, PARK, 0);

        assert_eq!(
            left.trace,
            [
                Call::event("Parcel").with_data(GUARD_A + 1),
                Call::event("Bin"),
                Call::event("Shed"),
                Call::exit("Parcel").with_data(GUARD_A + 1),
                Call::dropped("Parcel", GUARD_A + 1),
                Call::exit("Bin"),
                Call::exit("Shed"),
                Call::effect("Taken"),
                Call::entry("Idle"),
            ]
        );

        let step = send(&mut model, RECALL, GUARD_C);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Shed"),
                Call::entry("Bin"),
                Call::entry("Parcel").with_data(GUARD_A + 1),
            ]
        );
    }

    #[test]
    fn recall_of_shed_restores_the_leaf_that_deep_history_recorded() {
        let mut model = started();

        send(&mut model, SHED, 0);
        send(&mut model, SWAP, GUARD_D);
        send(&mut model, PARK, 0);

        let step = send(&mut model, RECALL, GUARD_B);

        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Shed"),
                Call::entry("Bin"),
                Call::entry("Parcel").with_data(GUARD_D),
            ]
        );
    }

    #[test]
    fn recall_of_bin_after_its_final_state_enters_the_default_history_target() {
        let mut model = started();

        send(&mut model, SHED, 0);
        send(&mut model, SEAL, 0);
        send(&mut model, PARK, 0);

        let step = send(&mut model, RECALL, GUARD_C);

        // The default history target `Sack` has no effect. The initial
        // transition of `Bin` would run the effect `BinInitial`.
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Shed"),
                Call::entry("Bin"),
                Call::entry("Sack"),
            ]
        );
    }

    #[test]
    fn dig_records_plant_before_the_fork_leaves_it_and_recall_restores_rest() {
        let mut model = started();

        send(&mut model, BEGIN, 0);

        let step = send(&mut model, DIG, GUARD_A);

        // `Plant` stays active while `Rest` exits and `Pit` enters. The choice
        // `Fork` then leaves `Pit` and `Plant`, after the leaf is gone.
        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Rest"),
                Call::exit("Rest"),
                Call::effect("Taken"),
                Call::entry("Pit"),
                Call::choice("Fork"),
                Call::exit("Pit"),
                Call::exit("Plant"),
                Call::effect("Taken"),
                Call::entry("Idle"),
            ]
        );

        let step = send(&mut model, RECALL, 0);

        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Plant"),
                Call::entry("Rest"),
                Call::completion("Rest"),
            ]
        );
    }

    #[test]
    fn fork_without_a_guard_enters_hole_and_pit_sends_dig_back_to_rest() {
        let mut model = started();

        send(&mut model, BEGIN, 0);

        let step = send(&mut model, DIG, 0);

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Rest"),
                Call::exit("Rest"),
                Call::effect("Taken"),
                Call::entry("Pit"),
                Call::choice("Fork"),
                Call::effect("Taken"),
                Call::entry("Hole"),
            ]
        );

        let step = send(&mut model, DIG, 0);

        assert_eq!(
            step.trace,
            [
                Call::event("Hole"),
                Call::event("Pit"),
                Call::exit("Hole"),
                Call::exit("Pit"),
                Call::effect("Taken"),
                Call::entry("Rest"),
                Call::completion("Rest"),
            ]
        );
    }

    #[test]
    fn back_from_cooling_restores_cooling_because_the_history_target_records_warm() {
        let mut model = started();

        send(&mut model, ENTER, 5);
        send(&mut model, SWAP, 0);

        let step = send(&mut model, BACK, 0);

        // `Warm` stays active, and the history target records it with the leaf
        // `Cooling`. The restoration enters this leaf and not the default
        // history target.
        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Cooling"),
                Call::exit("Cooling"),
                Call::effect("Taken"),
                Call::entry("Cooling"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration {
                active: vec![
                    Active::new("Plant"),
                    Active::new("Warm"),
                    Active::new("Cooling"),
                ],
                inside: None,
            })
        );
    }
}
