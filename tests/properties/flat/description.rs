//! The description of the `flat` fixture for the model.

use super::{GO, HALT, HOLD, LEAVE, PING, STOP};
use crate::harness::{GUARD_A, GUARD_B, GUARD_C};
use crate::model::{Answer, Condition, Data, Description, Rule, Target, Vertex};

fn go(name: &'static str, effect: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(effect))
}

/// Returns the description of the machine.
pub fn description() -> Description {
    let to_run = Target::vertex("Run")
        .with_data(Data::Payload)
        .with_effect("Start");
    let restart = Target::vertex("Run")
        .with_data(Data::Payload)
        .with_effect("Restart");

    Description::new(Target::vertex("Idle").with_effect("Boot"))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(GO, Answer::Transition(to_run)))
                .on(Rule::on_kind(PING, Answer::Handled))
                .on(Rule::on_kind(HOLD, Answer::Defer))
                .on(Rule::on_kind(
                    STOP,
                    Answer::Transition(Target::vertex("Over")),
                ))
                .on(Rule::on_kind(
                    HALT,
                    Answer::Transition(Target::terminate().with_effect("Halt")),
                ))
                .on(Rule::on_kind(
                    LEAVE,
                    Answer::Transition(Target::exit("Left").with_effect("Leave")),
                )),
        )
        .with(
            Vertex::simple("Run")
                .with_data()
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    Condition::ANY.with_bits_set(GUARD_B),
                    go("Wait", "Completed"),
                )
                .bumping(2)])
                .on(Rule::if_met(
                    Condition::of_kind(GO).with_bits_set(GUARD_A),
                    Answer::Handled,
                )
                .bumping(1))
                .on(Rule::on_kind(GO, Answer::Transition(restart)))
                .on(Rule::on_kind(PING, go("Idle", "Stop")))
                .on(Rule::on_kind(
                    STOP,
                    Answer::Transition(Target::vertex("Wait")),
                ))
                .on(Rule::on_kind(
                    HALT,
                    Answer::Transition(Target::exit("Left")),
                )),
        )
        .with(
            Vertex::simple("Wait")
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    Condition::of_kind(GO).with_bits_set(GUARD_C),
                    go("Idle", "Wake"),
                )])
                .on(Rule::on_kind(GO, go("Idle", "Wake")))
                .on(Rule::on_kind(PING, Answer::Handled)),
        )
        .with(Vertex::final_state("Over"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Active, Call, Configuration, Event, Failure, Model, Response, Termination};

    fn started() -> (Model, Vec<Call>) {
        let mut model = Model::new(description());
        let step = model.init();

        assert_eq!(step.result, Ok(()));

        (model, step.trace)
    }

    fn event(kind: u32, bits: u32) -> Event {
        Event { kind, bits }
    }

    #[test]
    fn init_runs_the_boot_effect_before_the_entry_of_idle() {
        let (model, trace) = started();

        assert_eq!(trace, [Call::effect("Boot"), Call::entry("Idle")]);
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Idle"]))
        );
    }

    #[test]
    fn go_with_the_completion_guard_chains_from_run_to_wait_and_drops_the_data_after_the_exit() {
        let (mut model, _) = started();

        // Entering `Run` gives it the payload as data. Its completion function
        // adds 2 to the data and takes the transition to `Wait`, where the
        // completion function does not match the missing guard.
        let step = model.handle(event(GO, GUARD_B));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Start"),
                Call::entry("Run").with_data(GUARD_B),
                Call::completion("Run").with_data(GUARD_B),
                Call::exit("Run").with_data(GUARD_B + 2),
                Call::dropped("Run", GUARD_B + 2),
                Call::effect("Completed"),
                Call::entry("Wait"),
                Call::completion("Wait"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Wait"]))
        );
    }

    #[test]
    fn go_with_the_first_guard_changes_the_data_of_run_without_a_transition() {
        let (mut model, _) = started();

        model.handle(event(GO, 0));

        let step = model.handle(event(GO, GUARD_A));

        assert_eq!(step.result, Ok(Response::Consumed));
        assert_eq!(step.trace, [Call::event("Run").with_data(0)]);
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration {
                active: vec![Active::new("Run").with_data(1)],
                inside: None,
            })
        );
    }

    #[test]
    fn stop_in_idle_completes_the_machine_without_the_entry_of_the_final_state() {
        let (mut model, _) = started();

        let step = model.handle(event(STOP, 0));

        assert_eq!(step.result, Ok(Response::Terminated));
        assert_eq!(step.trace, [Call::event("Idle"), Call::exit("Idle")]);
        assert_eq!(model.termination(), Some(Termination::Completed));
    }

    #[test]
    fn halt_in_idle_skips_the_exit_of_idle_and_runs_the_effect() {
        let (mut model, _) = started();

        let step = model.handle(event(HALT, 0));

        assert_eq!(step.result, Ok(Response::Terminated));
        assert_eq!(step.trace, [Call::event("Idle"), Call::effect("Halt")]);
        assert_eq!(model.termination(), Some(Termination::Terminated));
    }

    #[test]
    fn failing_exit_of_run_poisons_the_machine_after_the_drop_of_its_data() {
        let (mut model, _) = started();

        model.handle(event(GO, 5));
        model.arm(Call::exit("Run"));

        let step = model.handle(event(PING, 0));

        assert_eq!(
            step.result,
            Err(Failure::Execution {
                error: Call::exit("Run").with_data(5),
                recovered: false,
            })
        );
        assert_eq!(
            step.trace,
            [
                Call::event("Run").with_data(5),
                Call::exit("Run").with_data(5),
                Call::dropped("Run", 5),
            ]
        );
        assert!(model.is_poisoned());
    }
}
