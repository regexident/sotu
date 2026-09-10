//! The description of the `pseudostates` fixture for the model.

use super::{AGAIN, BEGIN, END, ENTER, HOLD, LOCAL, MIX, PARK, SEAL, SPLIT, SWAP, WARM};
use crate::harness::{GUARD_A, GUARD_B, GUARD_C, GUARD_D};
use crate::model::{Answer, Branch, Condition, Counting, Data, Description, Rule, Target, Vertex};

fn go(name: &'static str, effect: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(effect))
}

fn go_plain(name: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name))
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
                .on(Rule::on_kind(END, go_plain("Over"))),
        )
        .with(Vertex::final_state("Over"))
        .with(
            Vertex::composite("Plant", Target::vertex("Seed").with_effect("PlantInitial"))
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(with_guard(GUARD_B), go("Idle", "Completed"))])
                .on(Rule::on_kind(HOLD, Answer::Defer))
                .on(Rule::on_kind(PARK, go("Idle", "Taken")))
                .on(Rule::on_kind(
                    LOCAL,
                    Answer::LocalTransition(Target::vertex("Split").with_effect("Tick")),
                ))
                .on(Rule::on_kind(AGAIN, go("Seed", "Tick"))),
        )
        .with(
            Vertex::composite(
                "Warm",
                Target::vertex("Heating")
                    .with_data(Data::Fixed(1))
                    .with_effect("WarmInitial"),
            )
            .inside("Plant")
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
                .on(Rule::on_kind(SEAL, go_plain("Spent"))),
        )
        .with(Vertex::final_state("Spent").inside("Plant"))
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
    use crate::model::{Call, Configuration, Event, Failure, Model, Response, Step};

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
}
