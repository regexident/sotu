//! The description of the `hierarchy` fixture for the model.

use super::{AGAIN, CLOSE, END, ENTER, HOLD, LEAVE, LOCAL, PING, SEAL, SWAP, UP};
use crate::harness::{GUARD_A, GUARD_B, GUARD_C, GUARD_D};
use crate::model::{Answer, Condition, Data, Description, Rule, Target, Vertex};

fn go(name: &'static str, effect: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(effect))
}

fn go_plain(name: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name))
}

fn leave_to(exit_point: &'static str) -> Answer {
    Answer::Transition(Target::exit(exit_point).with_effect("Taken"))
}

/// Returns the description of the machine. The machine has a recovery function
/// if `recovers` is `true`.
pub fn description(recovers: bool) -> Description {
    let description = Description::new(Target::vertex("Run").with_effect("Start"))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(
                    ENTER,
                    Answer::Transition(
                        Target::vertex("Step")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    ),
                ))
                .on(Rule::on_kind(PING, Answer::Handled))
                .on(Rule::on_kind(HOLD, Answer::Defer))
                .on(Rule::on_kind(END, go_plain("Done"))),
        )
        .with(
            Vertex::composite("Run", Target::vertex("Work").with_effect("RunInitial"))
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    Condition::ANY.with_bits_set(GUARD_D),
                    go("Idle", "Completed"),
                )])
                .on(Rule::on_kind(LEAVE, go("Idle", "Left")))
                .on(Rule::if_met(
                    Condition::of_kind(PING).with_bits_clear(GUARD_A),
                    Answer::Handled,
                ))
                .on(Rule::on_kind(
                    LOCAL,
                    Answer::LocalTransition(Target::vertex("Rest").with_effect("Taken")),
                ))
                .on(Rule::on_kind(AGAIN, go("Run", "Taken")))
                .on(Rule::on_kind(END, leave_to("Finished")))
                .on(Rule::on_kind(CLOSE, go_plain("Closed"))),
        )
        .with(
            Vertex::composite(
                "Work",
                Target::vertex("Step")
                    .with_data(Data::Fixed(1))
                    .with_effect("WorkInitial"),
            )
            .inside("Run")
            .with_entry()
            .with_exit()
            .with_completion([Rule::if_met(
                Condition::ANY.with_bits_set(GUARD_C),
                go("Rest", "Completed"),
            )])
            .on(Rule::on_kind(
                LOCAL,
                Answer::LocalTransition(Target::vertex("Pause").with_effect("Taken")),
            ))
            .on(Rule::on_kind(SEAL, go_plain("Sealed")))
            .on(Rule::if_met(
                Condition::of_kind(AGAIN).with_bits_set(GUARD_B),
                go("Work", "Taken"),
            )),
        )
        .with(
            Vertex::simple("Step")
                .inside("Work")
                .with_data()
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(SWAP, go("Pause", "Taken")))
                .on(Rule::on_kind(UP, go("Work", "Taken")))
                .on(Rule::if_met(
                    Condition::of_kind(PING).with_bits_set(GUARD_A),
                    Answer::Handled,
                )
                .bumping(2))
                .on(Rule::on_kind(
                    END,
                    Answer::Transition(Target::terminate().with_effect("Taken")),
                )),
        )
        .with(
            Vertex::simple("Pause")
                .inside("Work")
                .with_entry()
                .with_exit()
                .on(Rule::if_met(
                    Condition::of_kind(SWAP).with_bits_set(GUARD_B),
                    Answer::Transition(
                        Target::vertex("Step")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    ),
                ))
                .on(Rule::on_kind(SWAP, go("Rest", "Taken")))
                .on(Rule::on_kind(UP, go("Run", "Taken")))
                .on(Rule::on_kind(END, leave_to("Aborted")))
                .on(Rule::on_kind(HOLD, Answer::Defer)),
        )
        .with(Vertex::final_state("Sealed").inside("Work"))
        .with(
            Vertex::simple("Rest")
                .inside("Run")
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    Condition::ANY.with_bits_set(GUARD_A | GUARD_C),
                    go("Pause", "Completed"),
                )])
                .on(Rule::on_kind(SWAP, go("Work", "Taken"))),
        )
        .with(Vertex::final_state("Closed").inside("Run"))
        .with(Vertex::final_state("Done"));

    match recovers {
        true => description.with_recovery(
            Target::vertex("Step")
                .with_data(Data::Fixed(9))
                .with_effect("Recovered"),
        ),
        false => description,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Active, Call, Configuration, Event, Failure, Model, Response, Termination};

    fn started(recovers: bool) -> Model {
        let mut model = Model::new(description(recovers));
        let step = model.init();

        assert_eq!(step.result, Ok(()));
        assert_eq!(
            step.trace,
            [
                Call::effect("Start"),
                Call::entry("Run"),
                Call::effect("RunInitial"),
                Call::entry("Work"),
                Call::effect("WorkInitial"),
                Call::entry("Step").with_data(1),
            ]
        );

        model
    }

    fn event(kind: u32, bits: u32) -> Event {
        Event { kind, bits }
    }

    fn step_data(value: u32) -> Option<Configuration> {
        Some(Configuration {
            active: vec![
                Active::new("Run"),
                Active::new("Work"),
                Active::new("Step").with_data(value),
            ],
            inside: None,
        })
    }

    #[test]
    fn init_enters_the_three_levels_and_gives_step_its_fixed_data() {
        let model = started(false);

        assert_eq!(model.configuration().cloned(), step_data(1));
    }

    #[test]
    fn seal_enters_work_again_down_to_its_final_state_and_its_completion_function_leaves_work() {
        let mut model = started(false);

        // The transition of `Work` to its own final state is external, so
        // `Work` exits and enters. The completion function of `Work` then goes
        // to its sibling `Rest`, whose own completion function does not match.
        let step = model.handle(event(SEAL, GUARD_C));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Step").with_data(1),
                Call::event("Work"),
                Call::exit("Step").with_data(1),
                Call::dropped("Step", 1),
                Call::exit("Work"),
                Call::entry("Work"),
                Call::completion("Work"),
                Call::exit("Work"),
                Call::effect("Completed"),
                Call::entry("Rest"),
                Call::completion("Rest"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Run", "Rest"]))
        );
    }

    #[test]
    fn end_in_step_terminates_after_the_effect_and_then_drops_the_data() {
        let mut model = started(false);

        let step = model.handle(event(END, 0));

        assert_eq!(step.result, Ok(Response::Terminated));
        assert_eq!(
            step.trace,
            [
                Call::event("Step").with_data(1),
                Call::effect("Taken"),
                Call::dropped("Step", 1),
            ]
        );
        assert_eq!(model.termination(), Some(Termination::Terminated));
    }

    #[test]
    fn end_in_pause_exits_every_state_and_then_runs_the_effect_before_the_exit_point() {
        let mut model = started(false);

        model.handle(event(SWAP, 0));

        let step = model.handle(event(END, 0));

        assert_eq!(step.result, Ok(Response::Terminated));
        assert_eq!(
            step.trace,
            [
                Call::event("Pause"),
                Call::exit("Pause"),
                Call::exit("Work"),
                Call::exit("Run"),
                Call::effect("Taken"),
            ]
        );
        assert_eq!(model.termination(), Some(Termination::Exited("Aborted")));
    }

    #[test]
    fn failing_exit_with_a_recovery_function_enters_step_with_the_fixed_data_of_the_recovery() {
        let mut model = started(true);

        model.arm(Call::exit("Step"));

        let step = model.handle(event(SWAP, 0));

        assert_eq!(
            step.result,
            Err(Failure::Execution {
                error: Call::exit("Step").with_data(1),
                recovered: true,
            })
        );
        assert_eq!(
            step.trace,
            [
                Call::event("Step").with_data(1),
                Call::exit("Step").with_data(1),
                Call::recovery(),
                Call::dropped("Step", 1),
                Call::effect("Recovered"),
                Call::entry("Run"),
                Call::entry("Work"),
                Call::entry("Step").with_data(9),
            ]
        );
        assert_eq!(model.configuration().cloned(), step_data(9));
    }

    #[test]
    fn local_transition_of_work_keeps_work_and_run_active() {
        let mut model = started(false);

        let step = model.handle(event(LOCAL, 0));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Step").with_data(1),
                Call::event("Work"),
                Call::exit("Step").with_data(1),
                Call::dropped("Step", 1),
                Call::effect("Taken"),
                Call::entry("Pause"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Run", "Work", "Pause"]))
        );
    }
}
