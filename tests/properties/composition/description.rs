//! The description of the `composition` fixture for the model.

use super::{
    CLUSTER, G_BAIL, G_CHUTE, G_CLASH, G_FINISH, G_HOLD, G_NOTE, G_PICK, G_QUIT, G_REACH, G_STEP,
    G_STOP, GO_ALPHA, GO_BETA, GO_DELTA, GO_EPSILON, GO_GAMMA, GO_ZETA, HOME, M_END, M_LEAVE,
    M_NEXT, M_NOTE, M_PICK, M_RELAY, N_BACK, N_NOTE, N_QUIT, N_STEP, PING, RECALL, REOPEN, SETTLE,
    VIA_ALPHA, VIA_BETA, VIA_DELTA, VIA_GAMMA, gadget_kinds, mini_kinds, nest_kinds,
};
use crate::answers::{go, go_plain, recall, with_bit};
use crate::harness::{GUARD_A, GUARD_B, GUARD_C, GUARD_D};
use crate::model::{
    Answer, Branch, Condition, Data, Description, HistoryKind, Name, Reply, Rule, Target, Vertex,
};

/// Returns the answer that leaves through the exit point `exit_point` with the
/// effect `effect`.
fn leave(exit_point: Name, effect: Name) -> Answer {
    Answer::Transition(Target::exit(exit_point).with_effect(effect))
}

fn stop() -> Answer {
    Answer::Transition(Target::terminate().with_effect("Taken"))
}

/// The entry points of `Alpha` for the guard bits `GUARD_C` and `GUARD_D`: both,
/// `GUARD_C` only, `GUARD_D` only, and none.
const ALPHA_POINTS: [Name; 4] = ["Leave", "Region", "Recall", "Inside"];

/// The entry points of `Beta` for the same four cases.
const BETA_POINTS: [Name; 4] = ["Initial", "Parked", "Done", "Inside"];

/// The entry points of `Gamma` for the same four cases.
const GAMMA_POINTS: [Name; 4] = ["Initial", "Last", "Skip", "Skip"];

/// The entry points of `Delta` for the same four cases.
const DELTA_POINTS: [Name; 4] = ["Initial", "Lobby", "Bay", "Deep"];

/// Returns `vertex` with the four rules of the event kind `kind` that go to the
/// submachine state `state` through an entry point. The guard bits `GUARD_C` and
/// `GUARD_D` select the entry point: `points` lists the choice for both bits, for
/// `GUARD_C` only, for `GUARD_D` only, and for none.
fn through(vertex: Vertex, kind: u32, state: Name, points: [Name; 4]) -> Vertex {
    let both = Condition::of_kind(kind).with_bits_set(GUARD_C | GUARD_D);
    let only_c = Condition::of_kind(kind)
        .with_bits_set(GUARD_C)
        .with_bits_clear(GUARD_D);
    let only_d = Condition::of_kind(kind)
        .with_bits_set(GUARD_D)
        .with_bits_clear(GUARD_C);
    let neither = Condition::of_kind(kind);
    let mut vertex = vertex;

    for (when, point) in [both, only_c, only_d, neither].into_iter().zip(points) {
        vertex = vertex.on(Rule::if_met(
            when,
            Answer::Transition(Target::vertex(state).via(point).with_effect("Taken")),
        ));
    }

    vertex
}

/// Returns the description of the child type `Gadget`.
pub fn gadget() -> Description {
    Description::new(Target::vertex("Region").with_effect("GadgetStart"))
        .with_entry_point(
            "Initial",
            Target::vertex("Region").with_effect("GadgetStart"),
        )
        .with_entry_point(
            "Inside",
            Target::vertex("Leaf")
                .with_data(Data::Fixed(7))
                .with_effect("Entered"),
        )
        .with_entry_point("Region", Target::vertex("Region").with_effect("Entered"))
        .with_entry_point("Recall", Target::history("Region").with_effect("Entered"))
        .with_entry_point("Parked", Target::vertex("Rest").with_effect("Entered"))
        .with_entry_point("Done", Target::vertex("Finished").with_effect("Entered"))
        .with_entry_point("Leave", Target::exit("Done").with_effect("Quit"))
        .with_entry_point("Abort", Target::exit("Failed").with_effect("Bailed"))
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
            .on(Rule::on_kind(G_STOP, go("Rest", "Left")))
            .on(Rule::on_kind(G_BAIL, leave("Failed", "Bailed"))),
        )
        .with(
            Vertex::choice(
                "Pick",
                [
                    Branch::to(Target::exit("Failed").with_effect("Picked"))
                        .if_met(with_bit(GUARD_C | GUARD_D)),
                    Branch::to(Target::exit("Picked").with_effect("Picked"))
                        .if_met(with_bit(GUARD_C)),
                    Branch::to(Target::vertex("Side").with_effect("Taken")),
                ],
            )
            .inside("Region"),
        )
        .with(
            Vertex::simple("Leaf")
                .inside("Region")
                .with_data()
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(G_NOTE, Answer::Handled))
                .on(Rule::on_kind(G_STEP, go("Side", "Taken")))
                .on(Rule::on_kind(G_FINISH, go("Finished", "Taken")))
                .on(Rule::on_kind(G_QUIT, leave("Done", "Quit")))
                .on(Rule::on_kind(G_PICK, go("Pick", "Taken")))
                .on(Rule::on_kind(G_CHUTE, go("Chute", "Taken"))),
        )
        .with(Vertex::composite("Chute", Target::exit("Done").with_effect("Quit")).inside("Region"))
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
                .on(Rule::on_kind(G_STOP, stop()))
                .on(Rule::on_kind(G_QUIT, leave("Failed", "Bailed")))
                .on(Rule::on_kind(G_PICK, go("Pick", "Taken"))),
        )
        .with(Vertex::final_state("Sealed").inside("Region"))
        .with(
            Vertex::simple("Rest")
                .with_entry()
                .with_exit()
                .with_completion([
                    Rule::if_met(
                        Condition::ANY.with_bits_set(GUARD_B),
                        go("Finished", "Completed"),
                    ),
                    Rule::if_met(with_bit(GUARD_A | GUARD_C), leave("Done", "Quit")),
                ])
                .on(Rule::on_kind(G_STEP, go("Region", "Taken")))
                .on(Rule::on_kind(G_FINISH, go_plain("Finished")))
                .on(Rule::on_kind(G_QUIT, leave("Done", "Quit")))
                .on(Rule::on_kind(G_HOLD, Answer::Defer))
                .on(Rule::on_kind(G_REACH, recall("Region"))),
        )
        .with(Vertex::final_state("Finished"))
        .with_recovery(Target::vertex("Rest").with_effect("Recovered"))
}

/// Returns the description of the child type `Nest`. Its submachine state `Bay`
/// runs a `Mini`.
pub fn nest() -> Description {
    Description::new(Target::vertex("Lobby").with_effect("NestStart"))
        .with_entry_point("Initial", Target::vertex("Lobby").with_effect("NestStart"))
        .with_entry_point("Lobby", Target::vertex("Lobby").with_effect("Entered"))
        .with_entry_point("Bay", Target::vertex("Bay").with_effect("Entered"))
        .with_entry_point(
            "Deep",
            Target::vertex("Bay").via("Skip").with_effect("Entered"),
        )
        .with(
            Vertex::simple("Lobby")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(N_NOTE, Answer::Handled))
                .on(Rule::on_kind(N_STEP, go("Bay", "Taken")))
                .on(Rule::on_kind(N_QUIT, leave("Out", "Quit"))),
        )
        .with(
            Vertex::submachine("Bay", mini(), mini_kinds())
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(with_bit(GUARD_B), go("Lobby", "Completed"))])
                .on(Rule::on_kind(N_BACK, go("Lobby", "Taken")))
                .replying(Reply::to(
                    "Bye",
                    Target::exit("Chain").with_effect("Continued"),
                )),
        )
}

/// Returns the description of the child type `Mini`.
pub fn mini() -> Description {
    Description::new(Target::vertex("Bit").with_effect("MiniStart"))
        .with_entry_point("Initial", Target::vertex("Bit").with_effect("MiniStart"))
        .with_entry_point("Skip", Target::vertex("Byte").with_effect("Entered"))
        .with_entry_point("Last", Target::vertex("Over").with_effect("Entered"))
        .with(
            Vertex::simple("Bit")
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    with_bit(GUARD_A | GUARD_B),
                    leave("Bye", "Quit"),
                )])
                .on(Rule::if_met(
                    Condition::of_kind(M_NOTE).with_bits_set(GUARD_A),
                    Answer::Handled,
                ))
                .on(Rule::on_kind(M_NEXT, go("Byte", "Taken")))
                .on(Rule::on_kind(M_END, stop()))
                .on(Rule::on_kind(M_LEAVE, leave("Bye", "Quit")))
                .on(Rule::on_kind(M_PICK, go("Select", "Taken")))
                .on(Rule::on_kind(M_RELAY, go("Bite", "Taken"))),
        )
        .with(
            Vertex::simple("Bite")
                .with_entry()
                .with_exit()
                .with_completion([
                    Rule::if_met(with_bit(GUARD_B), leave("Bye", "Quit")),
                    Rule::if_met(with_bit(GUARD_A), go("Select", "Taken")),
                ])
                .on(Rule::on_kind(M_NEXT, go("Over", "Taken"))),
        )
        .with(
            Vertex::simple("Byte")
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    with_bit(GUARD_A | GUARD_D),
                    leave("Bye", "Bailed"),
                )])
                .on(Rule::on_kind(M_NEXT, go("Over", "Taken")))
                .on(Rule::on_kind(M_LEAVE, leave("Bye", "Bailed")))
                .on(Rule::on_kind(M_PICK, go("Select", "Taken"))),
        )
        .with(Vertex::choice(
            "Select",
            [
                Branch::to(Target::exit("Bye").with_effect("Picked")).if_met(with_bit(GUARD_C)),
                Branch::to(Target::vertex("Byte").with_effect("Taken")),
            ],
        ))
        .with(Vertex::final_state("Over"))
}

/// Returns the description of the parent. The parent has a recovery function
/// if `recovers` is `true`.
pub fn description(recovers: bool) -> Description {
    let idle = Vertex::simple("Idle")
        .with_entry()
        .with_exit()
        .on(Rule::on_kind(GO_ALPHA, go("Alpha", "Taken")))
        .on(Rule::on_kind(GO_BETA, go("Beta", "Taken")))
        .on(Rule::on_kind(GO_GAMMA, go("Gamma", "Taken")))
        .on(Rule::on_kind(CLUSTER, go("Group", "Taken")))
        .on(Rule::on_kind(RECALL, recall("Group")))
        .on(Rule::on_kind(PING, Answer::Handled));
    let idle = through(idle, VIA_ALPHA, "Alpha", ALPHA_POINTS);
    let idle = through(idle, VIA_BETA, "Beta", BETA_POINTS);
    let idle = through(idle, VIA_GAMMA, "Gamma", GAMMA_POINTS);
    let idle = idle.on(Rule::on_kind(GO_DELTA, go("Delta", "Taken")));
    let idle = through(idle, VIA_DELTA, "Delta", DELTA_POINTS);
    let idle = idle
        .on(Rule::on_kind(GO_EPSILON, go("Epsilon", "Taken")))
        .on(Rule::on_kind(GO_ZETA, go("Zeta", "Taken")))
        .on(Rule::on_kind(REOPEN, recall("Depot")))
        .on(Rule::on_kind(G_NOTE, recall("Depot")))
        .on(Rule::on_kind(M_NOTE, recall("Depot")))
        .on(Rule::on_kind(N_NOTE, recall("Depot")));
    let group = Vertex::composite("Group", Target::vertex("Held").with_effect("GroupInitial"))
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
        ));
    let group = through(group, VIA_BETA, "Beta", BETA_POINTS);
    let held = Vertex::simple("Held")
        .inside("Group")
        .with_entry()
        .with_exit()
        .on(Rule::on_kind(GO_ALPHA, go("Alpha", "Taken")))
        .on(Rule::if_met(
            Condition::of_kind(PING).with_bits_set(GUARD_A),
            Answer::Handled,
        ));
    let held = through(held, VIA_ALPHA, "Alpha", ALPHA_POINTS);
    let description = Description::new(Target::vertex("Idle").with_effect("Start"))
        .with(idle)
        .with(group)
        .with(held)
        .with(
            Vertex::submachine("Alpha", gadget(), gadget_kinds())
                .inside("Group")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(G_NOTE, Answer::Handled))
                .on(Rule::on_kind(G_HOLD, Answer::Defer))
                .on(Rule::on_kind(G_CLASH, go("Held", "Taken")))
                .replying(Reply::to("Done", Target::vertex("AlphaDone")))
                .replying(Reply::to(
                    "Failed",
                    Target::terminate().with_effect("Continued"),
                ))
                .replying(Reply::to("Picked", Target::vertex("AlphaPicked"))),
        )
        .with(
            // The event map of `Beta` declines `G_NOTE`.
            Vertex::submachine(
                "Beta",
                gadget(),
                gadget_kinds().filter(|&kind| kind != G_NOTE),
            )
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
            .on(Rule::on_kind(G_REACH, recall("Group")))
            .replying(Reply::to("Done", Target::vertex("BetaDone")))
            .replying(Reply::to("Failed", Target::vertex("BetaFailed")))
            .replying(Reply::to("Picked", Target::vertex("BetaDone"))),
        )
        .with(
            Vertex::submachine("Gamma", mini(), mini_kinds())
                .with_entry()
                .with_exit()
                .with_completion([Rule::always(go("Idle", "Completed"))])
                .on(Rule::on_kind(RECALL, recall("Group")))
                .on(Rule::on_kind(PING, Answer::Handled))
                .replying(Reply::to("Bye", Target::vertex("GammaBye"))),
        )
        .with(
            Vertex::submachine("Delta", nest(), nest_kinds())
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(HOME, go("Idle", "Left")))
                .on(Rule::on_kind(N_NOTE, Answer::Handled))
                .replying(Reply::to("Out", Target::vertex("DeltaOut")))
                .replying(Reply::to("Chain", Target::vertex("DeltaChain"))),
        )
        .with(
            Vertex::composite(
                "Depot",
                Target::vertex("Epsilon").with_effect("DepotInitial"),
            )
            .with_history(HistoryKind::Deep, None)
            .with_entry()
            .with_exit()
            .on(Rule::on_kind(HOME, go("Idle", "Left")))
            .on(Rule::on_kind(CLUSTER, go("Idle", "Left")))
            .on(Rule::on_kind(PING, go("Idle", "Left")))
            .on(Rule::on_kind(GO_EPSILON, go("Epsilon", "Taken")))
            .on(Rule::on_kind(GO_ZETA, go("Zeta", "Taken"))),
        )
        .with(
            Vertex::submachine("Epsilon", gadget(), gadget_kinds())
                .inside("Depot")
                .with_entry()
                .with_exit()
                .with_completion([Rule::if_met(
                    Condition::ANY.with_bits_set(GUARD_B | GUARD_C),
                    go("Idle", "Completed"),
                )])
                .replying(Reply::to("Done", Target::vertex("EpsilonDone")))
                .replying(Reply::to(
                    "Failed",
                    Target::history("Depot").with_effect("Continued"),
                ))
                .replying(Reply::to(
                    "Picked",
                    Target::vertex("Idle").with_effect("Continued"),
                )),
        )
        .with(
            Vertex::submachine("Zeta", nest(), nest_kinds())
                .inside("Depot")
                .with_entry()
                .with_exit()
                .replying(Reply::to(
                    "Out",
                    Target::vertex("Idle").with_effect("Continued"),
                ))
                .replying(Reply::to(
                    "Chain",
                    Target::vertex("Idle").with_effect("Continued"),
                )),
        )
        .with(Vertex::choice(
            "AlphaDone",
            [
                Branch::to(Target::vertex("Held").with_effect("Continued"))
                    .if_met(with_bit(GUARD_A)),
                Branch::to(
                    Target::vertex("Alpha")
                        .via("Abort")
                        .with_effect("Continued"),
                )
                .if_met(with_bit(GUARD_B | GUARD_D)),
                Branch::to(Target::vertex("Alpha").with_effect("Continued"))
                    .if_met(with_bit(GUARD_B)),
                Branch::to(Target::history("Group").with_effect("Continued"))
                    .if_met(with_bit(GUARD_C)),
                Branch::to(Target::vertex("Idle").with_effect("Continued")),
            ],
        ))
        .with(Vertex::choice(
            "AlphaPicked",
            [
                Branch::to(Target::vertex("Held").with_effect("Continued"))
                    .if_met(with_bit(GUARD_A)),
                Branch::to(Target::vertex("Idle").with_effect("Continued"))
                    .if_met(with_bit(GUARD_B)),
                Branch::to(Target::history("Group").with_effect("Continued")),
            ],
        ))
        .with(Vertex::choice(
            "BetaDone",
            [
                Branch::to(Target::vertex("Idle").with_effect("Continued"))
                    .if_met(with_bit(GUARD_A)),
                Branch::to(Target::vertex("Group").with_effect("Continued"))
                    .if_met(with_bit(GUARD_B)),
                Branch::to(Target::vertex("Beta").with_effect("Continued")),
            ],
        ))
        .with(Vertex::choice(
            "BetaFailed",
            [
                Branch::to(Target::terminate().with_effect("Continued")).if_met(with_bit(GUARD_D)),
                Branch::to(Target::history("Group").with_effect("Continued")),
            ],
        ))
        .with(Vertex::choice(
            "GammaBye",
            [
                Branch::to(Target::vertex("Idle").with_effect("Continued"))
                    .if_met(with_bit(GUARD_A)),
                Branch::to(
                    Target::vertex("Alpha")
                        .via("Recall")
                        .with_effect("Continued"),
                )
                .if_met(with_bit(GUARD_C)),
                Branch::to(Target::vertex("Gamma").with_effect("Continued")),
            ],
        ))
        .with(Vertex::choice(
            "DeltaOut",
            [
                Branch::to(Target::vertex("Idle").with_effect("Continued"))
                    .if_met(with_bit(GUARD_A)),
                Branch::to(Target::vertex("Delta").via("Deep").with_effect("Continued"))
                    .if_met(with_bit(GUARD_B)),
                Branch::to(Target::vertex("Delta").with_effect("Continued")),
            ],
        ))
        .with(Vertex::choice(
            "DeltaChain",
            [
                Branch::to(Target::terminate().with_effect("Continued")).if_met(with_bit(GUARD_D)),
                Branch::to(Target::history("Group").with_effect("Continued")),
            ],
        ))
        .with(Vertex::choice(
            "EpsilonDone",
            [Branch::to(Target::vertex("Idle").with_effect("Continued"))],
        ));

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

    #[test]
    fn entering_alpha_through_the_inside_entry_point_skips_the_initial_transitions() {
        let mut model = started();

        let step = model.handle(event(VIA_ALPHA, 0));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Group"),
                Call::entry("Alpha"),
                Call::effect("Entered"),
                Call::entry("Region"),
                Call::entry("Leaf").with_data(7),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(
                Configuration::of(&["Group", "Alpha"]).with_inside(Configuration {
                    active: vec![Active::new("Region"), Active::new("Leaf").with_data(7)],
                    inside: None,
                })
            )
        );
    }

    #[test]
    fn entering_alpha_through_the_recall_entry_point_restores_the_default_without_a_record() {
        let mut model = started();

        let step = model.handle(event(VIA_ALPHA, GUARD_D));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Group"),
                Call::entry("Alpha"),
                Call::effect("Entered"),
                Call::entry("Region"),
                Call::effect("RegionInitial"),
                Call::entry("Leaf").with_data(3),
            ]
        );
    }

    #[test]
    fn entering_beta_through_the_done_entry_point_leaves_the_child_in_its_final_state() {
        let mut model = started();

        let step = model.handle(event(VIA_BETA, GUARD_D));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Beta"),
                Call::effect("Entered"),
                Call::completion("Beta"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            docked(&["Beta"], &["Finished"])
        );
    }

    #[test]
    fn entering_gamma_through_the_last_entry_point_completes_the_submachine_state() {
        let mut model = started();

        let step = model.handle(event(VIA_GAMMA, GUARD_C));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Gamma"),
                Call::effect("Entered"),
                Call::completion("Gamma"),
                Call::exit("Gamma"),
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
    fn entering_gamma_with_both_entry_bits_set_runs_the_initial_transition_of_the_child() {
        let mut model = started();

        let step = model.handle(event(VIA_GAMMA, GUARD_C | GUARD_D));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Gamma"),
                Call::effect("MiniStart"),
                Call::entry("Bit"),
                Call::completion("Bit"),
            ]
        );
    }

    #[test]
    fn quitting_alpha_maps_the_exit_point_and_runs_the_choice_after_the_exits() {
        let mut model = started();

        model.handle(event(GO_ALPHA, 0));

        let step = model.handle(event(G_QUIT, 0));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Leaf").with_data(3),
                Call::exit("Leaf").with_data(3),
                Call::exit("Region"),
                Call::effect("Quit"),
                Call::exit("Alpha"),
                Call::exit("Group"),
                Call::choice("AlphaDone"),
                Call::effect("Continued"),
                Call::entry("Idle"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Idle"]))
        );
    }

    #[test]
    fn a_choice_of_the_child_that_picks_the_exit_maps_the_exit_point_after_the_choice() {
        let mut model = started();

        model.handle(event(GO_ALPHA, 0));

        let step = model.handle(event(G_PICK, GUARD_C | GUARD_A));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Leaf").with_data(3),
                Call::exit("Leaf").with_data(3),
                Call::effect("Taken"),
                Call::choice("Pick"),
                Call::exit("Region"),
                Call::effect("Picked"),
                Call::exit("Alpha"),
                Call::exit("Group"),
                Call::choice("AlphaPicked"),
                Call::effect("Continued"),
                Call::entry("Group"),
                Call::entry("Held"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Group", "Held"]))
        );
    }

    #[test]
    fn entering_delta_through_the_deep_entry_point_enters_the_mini_through_its_entry_point() {
        let mut model = started();

        let step = model.handle(event(VIA_DELTA, 0));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Idle"),
                Call::exit("Idle"),
                Call::effect("Taken"),
                Call::entry("Delta"),
                Call::effect("Entered"),
                Call::entry("Bay"),
                Call::effect("Entered"),
                Call::entry("Byte"),
                Call::completion("Byte"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Delta"]).with_inside(
                Configuration::of(&["Bay"]).with_inside(Configuration::of(&["Byte"]))
            ))
        );
    }

    #[test]
    fn leaving_through_two_submachine_states_runs_the_choice_of_the_parent_after_all_exits() {
        let mut model = started();

        model.handle(event(GO_DELTA, 0));
        model.handle(event(N_STEP, 0));

        let step = model.handle(event(M_LEAVE, 0));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Bit"),
                Call::exit("Bit"),
                Call::effect("Quit"),
                Call::exit("Bay"),
                Call::effect("Continued"),
                Call::exit("Delta"),
                Call::choice("DeltaChain"),
                Call::effect("Continued"),
                Call::entry("Group"),
                Call::effect("GroupInitial"),
                Call::entry("Held"),
            ]
        );
        assert_eq!(
            model.configuration().cloned(),
            Some(Configuration::of(&["Group", "Held"]))
        );
    }

    #[test]
    fn an_outer_choice_that_returns_terminate_ends_the_machine_after_the_exits() {
        let mut model = started();

        model.handle(event(GO_DELTA, 0));
        model.handle(event(N_STEP, 0));

        let step = model.handle(event(M_LEAVE, GUARD_D));

        assert_eq!(step.result, Ok(Response::Terminated));
        assert_eq!(
            step.trace,
            [
                Call::event("Bit"),
                Call::exit("Bit"),
                Call::effect("Quit"),
                Call::exit("Bay"),
                Call::effect("Continued"),
                Call::exit("Delta"),
                Call::choice("DeltaChain"),
                Call::effect("Continued"),
            ]
        );
        assert_eq!(model.termination(), Some(Termination::Terminated));
    }

    #[test]
    fn leaving_gamma_through_the_exit_point_enters_alpha_through_an_entry_point_of_a_choice() {
        let mut model = started();

        model.handle(event(GO_GAMMA, 0));

        let step = model.handle(event(M_LEAVE, GUARD_C));

        assert_eq!(step.result, Ok(Response::Transitioned));
        assert_eq!(
            step.trace,
            [
                Call::event("Bit"),
                Call::exit("Bit"),
                Call::effect("Quit"),
                Call::exit("Gamma"),
                Call::choice("GammaBye"),
                Call::effect("Continued"),
                Call::entry("Group"),
                Call::entry("Alpha"),
                Call::effect("Entered"),
                Call::entry("Region"),
                Call::effect("RegionInitial"),
                Call::entry("Leaf").with_data(3),
            ]
        );
    }
}
