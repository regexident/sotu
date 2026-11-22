//! The description of the `composition` fixture for the model.

use super::{
    CLUSTER, G_CLASH, G_FINISH, G_HOLD, G_NOTE, G_REACH, G_STEP, G_STOP, GO_ALPHA, GO_BETA,
    GO_GAMMA, HOME, M_END, M_NEXT, M_NOTE, PING, RECALL, SETTLE, gadget_kinds, mini_kinds,
};
use crate::harness::{GUARD_A, GUARD_B, GUARD_D};
use crate::model::{Answer, Condition, Data, Description, HistoryKind, Rule, Target, Vertex};

fn go(name: &'static str, effect: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(effect))
}

fn go_plain(name: &'static str) -> Answer {
    Answer::Transition(Target::vertex(name))
}

fn recall(name: &'static str) -> Answer {
    Answer::Transition(Target::history(name).with_effect("Taken"))
}

fn stop() -> Answer {
    Answer::Transition(Target::terminate().with_effect("Taken"))
}

/// Returns the description of the child type `Gadget`.
pub fn gadget() -> Description {
    Description::new(Target::vertex("Region").with_effect("GadgetStart"))
        .with(
            Vertex::composite(
                "Region",
                Target::vertex("Leaf")
                    .with_data(Data::Fixed(3))
                    .with_effect("RegionInitial"),
            )
            .with_history(HistoryKind::Shallow, None)
            .with_entry()
            .with_exit()
            .with_completion([Rule::if_met(
                Condition::ANY.with_bits_set(GUARD_D),
                go("Rest", "Completed"),
            )])
            .on(Rule::on_kind(G_CLASH, go("Region", "Taken")))
            .on(Rule::on_kind(G_STOP, go("Rest", "Left"))),
        )
        .with(
            Vertex::simple("Leaf")
                .inside("Region")
                .with_data()
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(G_NOTE, Answer::Handled))
                .on(Rule::on_kind(G_STEP, go("Side", "Taken")))
                .on(Rule::on_kind(G_FINISH, go("Finished", "Taken"))),
        )
        .with(
            Vertex::simple("Side")
                .inside("Region")
                .with_entry()
                .with_exit()
                .on(Rule::if_met(
                    Condition::of_kind(G_NOTE).with_bits_set(GUARD_A),
                    Answer::Handled,
                ))
                .on(Rule::on_kind(
                    G_STEP,
                    Answer::Transition(
                        Target::vertex("Leaf")
                            .with_data(Data::Payload)
                            .with_effect("Taken"),
                    ),
                ))
                .on(Rule::on_kind(G_FINISH, go("Sealed", "Taken")))
                .on(Rule::on_kind(G_STOP, stop())),
        )
        .with(Vertex::final_state("Sealed").inside("Region"))
        .with(
            Vertex::simple("Rest")
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    Condition::ANY.with_bits_set(GUARD_B),
                    go("Finished", "Completed"),
                )])
                .on(Rule::on_kind(G_STEP, go("Region", "Taken")))
                .on(Rule::on_kind(G_FINISH, go_plain("Finished")))
                .on(Rule::on_kind(G_HOLD, Answer::Defer))
                .on(Rule::on_kind(G_REACH, recall("Region"))),
        )
        .with(Vertex::final_state("Finished"))
        .with_recovery(Target::vertex("Rest").with_effect("Recovered"))
}

/// Returns the description of the child type `Mini`.
pub fn mini() -> Description {
    Description::new(Target::vertex("Bit").with_effect("MiniStart"))
        .with(
            Vertex::simple("Bit")
                .with_entry()
                .with_exit()
                .on(Rule::if_met(
                    Condition::of_kind(M_NOTE).with_bits_set(GUARD_A),
                    Answer::Handled,
                ))
                .on(Rule::on_kind(M_NEXT, go("Byte", "Taken")))
                .on(Rule::on_kind(M_END, stop())),
        )
        .with(
            Vertex::simple("Byte")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(M_NEXT, go("Over", "Taken"))),
        )
        .with(Vertex::final_state("Over"))
}

/// Returns the description of the parent. The parent has a recovery function
/// if `recovers` is `true`.
pub fn description(recovers: bool) -> Description {
    let description = Description::new(Target::vertex("Idle").with_effect("Start"))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(GO_ALPHA, go("Alpha", "Taken")))
                .on(Rule::on_kind(GO_BETA, go("Beta", "Taken")))
                .on(Rule::on_kind(GO_GAMMA, go("Gamma", "Taken")))
                .on(Rule::on_kind(CLUSTER, go("Group", "Taken")))
                .on(Rule::on_kind(RECALL, recall("Group")))
                .on(Rule::on_kind(PING, Answer::Handled)),
        )
        .with(
            Vertex::composite("Group", Target::vertex("Held").with_effect("GroupInitial"))
                .with_history(HistoryKind::Shallow, None)
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(HOME, go("Idle", "Left")))
                .on(Rule::on_kind(GO_BETA, go("Beta", "Taken")))
                .on(Rule::on_kind(GO_GAMMA, go("Gamma", "Taken")))
                .on(Rule::on_kind(
                    SETTLE,
                    Answer::LocalTransition(Target::vertex("Held").with_effect("Taken")),
                ))
                .on(Rule::if_met(
                    Condition::of_kind(PING).with_bits_set(GUARD_B),
                    Answer::Handled,
                )),
        )
        .with(
            Vertex::simple("Held")
                .inside("Group")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(GO_ALPHA, go("Alpha", "Taken")))
                .on(Rule::if_met(
                    Condition::of_kind(PING).with_bits_set(GUARD_A),
                    Answer::Handled,
                )),
        )
        .with(
            Vertex::submachine("Alpha", gadget(), gadget_kinds())
                .inside("Group")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(G_NOTE, Answer::Handled))
                .on(Rule::on_kind(G_HOLD, Answer::Defer))
                .on(Rule::on_kind(G_CLASH, go("Held", "Taken"))),
        )
        .with(
            Vertex::submachine("Beta", gadget(), gadget_kinds())
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    Condition::ANY.with_bits_set(GUARD_B),
                    go("Idle", "Completed"),
                )])
                .on(Rule::if_met(
                    Condition::of_kind(G_NOTE).with_bits_set(GUARD_A),
                    Answer::Handled,
                ))
                .on(Rule::on_kind(HOME, go("Idle", "Left")))
                .on(Rule::on_kind(CLUSTER, go("Group", "Taken")))
                .on(Rule::on_kind(G_REACH, recall("Group"))),
        )
        .with(
            Vertex::submachine("Gamma", mini(), mini_kinds())
                .with_entry()
                .with_exit()
                .with_completion([Rule::always(go("Idle", "Completed"))])
                .on(Rule::on_kind(RECALL, recall("Group")))
                .on(Rule::on_kind(PING, Answer::Handled)),
        );

    match recovers {
        true => description.with_recovery(Target::vertex("Idle").with_effect("Recovered")),
        false => description,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composition::{G_FINISH, G_STEP};
    use crate::model::{Active, Call, Configuration, Event, Model, Response, Termination};

    fn started() -> Model {
        let mut model = Model::new(description(false));

        model.init();

        model
    }

    fn event(kind: u32, bits: u32) -> Event {
        Event { kind, bits }
    }

    fn docked(parents: &[&'static str], child: &[&'static str]) -> Option<Configuration> {
        Some(Configuration::of(parents).with_inside(Configuration::of(child)))
    }

    #[test]
    fn entering_alpha_from_idle_enters_group_then_alpha_then_the_default_leaf_of_the_child() {
        let mut model = started();

        let step = model.handle(event(GO_ALPHA, 0));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Group"),
                Call::entry("Alpha"),
                Call::effect("GadgetStart"),
                Call::entry("Region"),
                Call::effect("RegionInitial"),
                Call::entry("Leaf").with_data(3),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(
                Configuration::of(&["Group", "Alpha"]).with_inside(Configuration {
                    active: vec![Active::new("Region"), Active::new("Leaf").with_data(3)],
                    inside: None,
                })
            )
        );
    }

    #[test]
    fn child_handles_a_kind_of_its_own_before_the_handler_of_the_submachine_state() {
        let mut model = started();

        model.handle(event(GO_ALPHA, 0));

        let step = model.handle(event(G_NOTE, 0));

        assert_eq!(step.result, Ok(Response::Consumed));
        assert_eq!(step.trace, [Call::event("Leaf").with_data(3)]);
    }

    #[test]
    fn handler_of_the_submachine_state_answers_a_kind_that_the_child_leaves_unhandled() {
        let mut model = started();

        model.handle(event(GO_ALPHA, 0));
        model.handle(event(G_STEP, 0));

        let step = model.handle(event(G_HOLD, 0));

        assert_eq!(step.result, Ok(Response::Deferred(event(G_HOLD, 0))),);
        assert_eq!(
            step.trace,
            [
                Call::event("Side"),
                Call::event("Region"),
                Call::event("Alpha"),
            ]
        );
    }

    #[test]
    fn child_in_its_final_state_completes_beta_only_if_the_guard_bit_is_set() {
        let mut model = started();

        model.handle(event(GO_BETA, 0));

        let step = model.handle(event(G_FINISH, 0));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Leaf").with_data(3),
                Call::exit("Leaf").with_data(3),
                Call::dropped("Leaf", 3),
                Call::exit("Region"),
                Call::effect("Taken"),
                Call::completion("Beta"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            docked(&["Beta"], &["Finished"])
        );
    }

    #[test]
    fn child_in_its_final_state_completes_beta_into_idle_if_the_guard_bit_is_set() {
        let mut model = started();

        model.handle(event(GO_BETA, 0));

        let step = model.handle(event(G_FINISH, GUARD_B));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Leaf").with_data(3),
                Call::exit("Leaf").with_data(3),
                Call::dropped("Leaf", 3),
                Call::exit("Region"),
                Call::effect("Taken"),
                Call::completion("Beta"),
                Call::exit("Beta"),
                Call::effect("Completed"),
                Call::entry("Idle"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Idle"]))
        );
    }

    #[test]
    fn terminate_in_the_child_ends_the_root_machine_without_exits() {
        let mut model = started();

        model.handle(event(GO_GAMMA, 0));

        let step = model.handle(event(M_END, 0));

        assert_eq!(step.result, Ok(Response::Terminated));
        assert_eq!(step.trace, [Call::event("Bit"), Call::effect("Taken")]);
        assert_eq!(model.termination(), Some(Termination::Terminated));
    }
}
