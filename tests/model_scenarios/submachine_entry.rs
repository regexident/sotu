//! A parent that enters the child of a submachine state through an entry point
//! of the child.
//!
//! ```plain
//! top:    Idle
//!         Frame (composite)
//!           Dock (submachine state of middle, completes into Idle)
//! middle: Shell (composite, shallow history)
//!           Core
//!           Edge
//!         Slot (submachine state of inner)
//!         Route (choice)
//!         Done (final)
//! inner:  Home
//!         Away
//! ```
//!
//! `Idle` goes to `Dock` by default or through one of the entry points of the
//! middle machine, and the kind of the event selects the entry point. The
//! scenarios give the order of the calls that the scenario tests of the library
//! pin for the same machines. The trace of the model also has a call for each
//! handler that answers, which those machines do not write.

use crate::model::{
    Answer, Branch, Call, Configuration, Description, Event, HistoryKind, Model, Response, Rule,
    Target, Vertex,
};
use crate::rig::{effect, entry, event as handler, exit};

pub const VIA_CORE: u32 = 0;
const VIA_EDGE: u32 = 1;
const VIA_SHELL: u32 = 2;
const VIA_RECALL: u32 = 3;
const VIA_ROUTE: u32 = 4;
const VIA_INNER: u32 = 5;
pub const VIA_BROKEN: u32 = 6;
pub const VIA_FAIL: u32 = 7;
pub const VIA_FINISH: u32 = 8;
pub const VIA_STOP: u32 = 9;
const VIA_INITIAL: u32 = 10;
const BY_DEFAULT: u32 = 11;
pub const LEAVE: u32 = 12;

pub fn event(kind: u32) -> Event {
    Event { kind, bits: 0 }
}

fn inner() -> Description {
    Description::new(Target::vertex("Home").with_effect("inner.initial"))
        .with_entry_point("Away", Target::vertex("Away").with_effect("inner.point"))
        .with_entry_point("Broken", Target::vertex("Away").with_effect("inner.broken"))
        .with(Vertex::simple("Home").with_entry())
        .with(Vertex::simple("Away").with_entry())
}

pub fn middle() -> Description {
    let initial = Target::vertex("Shell").with_effect("middle.initial");

    Description::new(initial)
        .with_entry_point("Core", Target::vertex("Core").with_effect("point.core"))
        .with_entry_point("Edge", Target::vertex("Edge").with_effect("point.edge"))
        .with_entry_point("Shell", Target::vertex("Shell").with_effect("point.shell"))
        .with_entry_point(
            "Recall",
            Target::history("Shell").with_effect("point.recall"),
        )
        .with_entry_point("Route", Target::vertex("Route").with_effect("point.route"))
        .with_entry_point(
            "Inner",
            Target::vertex("Slot")
                .via("Away")
                .with_effect("point.inner"),
        )
        .with_entry_point(
            "InnerBroken",
            Target::vertex("Slot")
                .via("Broken")
                .with_effect("point.inner_broken"),
        )
        .with_entry_point("Fail", Target::vertex("Core").with_effect("point.fail"))
        .with_entry_point("Finish", Target::vertex("Done").with_effect("point.finish"))
        .with_entry_point("Stop", Target::terminate().with_effect("point.stop"))
        .with_entry_point("Initial", initial)
        .with(
            Vertex::composite("Shell", Target::vertex("Core").with_effect("shell.initial"))
                .with_history(
                    HistoryKind::Shallow,
                    Some(Target::vertex("Core").with_effect("shell.default")),
                )
                .with_entry()
                .with_exit(),
        )
        .with(
            Vertex::simple("Core")
                .inside("Shell")
                .with_entry()
                .with_exit(),
        )
        .with(
            Vertex::simple("Edge")
                .inside("Shell")
                .with_entry()
                .with_exit(),
        )
        .with(
            Vertex::submachine("Slot", inner(), [])
                .with_entry()
                .with_exit(),
        )
        .with(Vertex::choice(
            "Route",
            [Branch::to(Target::vertex("Edge").with_effect("route.edge"))],
        ))
        .with(Vertex::final_state("Done"))
}

fn through(entry_point: &'static str) -> Answer {
    Answer::Transition(
        Target::vertex("Dock")
            .via(entry_point)
            .with_effect("top.incoming"),
    )
}

pub fn top(middle: Description) -> Description {
    Description::new(Target::vertex("Idle"))
        .with(
            Vertex::simple("Idle")
                .with_entry()
                .with_exit()
                .on(Rule::on_kind(VIA_CORE, through("Core")))
                .on(Rule::on_kind(VIA_EDGE, through("Edge")))
                .on(Rule::on_kind(VIA_SHELL, through("Shell")))
                .on(Rule::on_kind(VIA_RECALL, through("Recall")))
                .on(Rule::on_kind(VIA_ROUTE, through("Route")))
                .on(Rule::on_kind(VIA_INNER, through("Inner")))
                .on(Rule::on_kind(VIA_BROKEN, through("InnerBroken")))
                .on(Rule::on_kind(VIA_FAIL, through("Fail")))
                .on(Rule::on_kind(VIA_FINISH, through("Finish")))
                .on(Rule::on_kind(VIA_STOP, through("Stop")))
                .on(Rule::on_kind(VIA_INITIAL, through("Initial")))
                .on(Rule::on_kind(
                    BY_DEFAULT,
                    Answer::Transition(Target::vertex("Dock").with_effect("top.incoming")),
                )),
        )
        .with(
            Vertex::composite("Frame", Target::vertex("Dock"))
                .with_entry()
                .with_exit(),
        )
        .with(
            Vertex::submachine("Dock", middle, [])
                .inside("Frame")
                .with_entry()
                .with_exit()
                .with_completion([Rule::always(Answer::Transition(
                    Target::vertex("Idle").with_effect("top.completed"),
                ))])
                .on(Rule::on_kind(
                    LEAVE,
                    Answer::Transition(Target::vertex("Idle").with_effect("top.leave")),
                )),
        )
}

pub fn started(description: Description) -> Model {
    let mut model = Model::new(description);
    let step = model.init();

    assert_eq!(step.result, Ok(()), "the initial transition fails");

    model
}

/// The calls of the transition of `Idle` that runs up to the entry of `Dock`.
fn to_dock() -> Vec<Call> {
    vec![
        handler("Idle"),
        exit("Idle"),
        effect("top.incoming"),
        entry("Frame"),
        entry("Dock"),
    ]
}

/// Returns the calls that `to_dock` returns, followed by `rest`.
pub fn after_dock(rest: &[Call]) -> Vec<Call> {
    let mut trace = to_dock();

    trace.extend_from_slice(rest);

    trace
}

/// Returns the configuration of the parent with `Dock` and the configuration
/// `inside` of its child.
pub fn docked(inside: Configuration) -> Option<Configuration> {
    Some(Configuration::of(&["Frame", "Dock"]).with_inside(inside))
}

#[test]
fn an_entry_point_to_a_state_in_a_composite_state_skips_every_initial_transition() {
    let mut model = started(top(middle()));

    let step = model.handle(event(VIA_CORE));

    assert_eq!(step.result, Ok(Response::Transitioned));
    // The initial effect of the child and the one of `Shell` do not run.
    assert_eq!(
        step.trace,
        after_dock(&[effect("point.core"), entry("Shell"), entry("Core")])
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(Configuration::of(&["Shell", "Core"]))
    );
}

#[test]
fn an_entry_point_to_a_composite_state_runs_the_initial_transition_of_that_state() {
    let mut model = started(top(middle()));

    let step = model.handle(event(VIA_SHELL));

    assert_eq!(step.result, Ok(Response::Transitioned));
    // The initial effect of the child does not run, and the one of `Shell` does.
    assert_eq!(
        step.trace,
        after_dock(&[
            effect("point.shell"),
            entry("Shell"),
            effect("shell.initial"),
            entry("Core"),
        ])
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(Configuration::of(&["Shell", "Core"]))
    );
}

#[test]
fn an_entry_point_to_a_history_without_a_record_enters_the_default_history_target() {
    let mut model = started(top(middle()));

    let step = model.handle(event(VIA_RECALL));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        after_dock(&[
            effect("point.recall"),
            entry("Shell"),
            effect("shell.default"),
            entry("Core"),
        ])
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(Configuration::of(&["Shell", "Core"]))
    );
}

#[test]
fn an_entry_point_to_a_history_restores_the_leaf_that_the_last_exit_recorded() {
    let mut model = started(top(middle()));

    model.handle(event(VIA_EDGE));

    let left = model.handle(event(LEAVE));
    let step = model.handle(event(VIA_RECALL));

    // The exit of the child records `Edge` in the history of `Shell`.
    assert_eq!(
        left.trace,
        [
            handler("Dock"),
            exit("Edge"),
            exit("Shell"),
            exit("Dock"),
            exit("Frame"),
            effect("top.leave"),
            entry("Idle"),
        ]
    );
    assert_eq!(step.result, Ok(Response::Transitioned));
    // The restored leaf enters without an initial effect or a default effect.
    assert_eq!(
        step.trace,
        after_dock(&[effect("point.recall"), entry("Shell"), entry("Edge")])
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(Configuration::of(&["Shell", "Edge"]))
    );
}

#[test]
fn an_entry_point_to_a_choice_resolves_the_choice_inside_the_child() {
    let mut model = started(top(middle()));

    let step = model.handle(event(VIA_ROUTE));

    assert_eq!(step.result, Ok(Response::Transitioned));
    assert_eq!(
        step.trace,
        after_dock(&[
            effect("point.route"),
            Call::choice("Route"),
            effect("route.edge"),
            entry("Shell"),
            entry("Edge"),
        ])
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(Configuration::of(&["Shell", "Edge"]))
    );
}

#[test]
fn an_entry_point_that_goes_to_a_submachine_state_enters_through_both_levels() {
    let mut model = started(top(middle()));

    let step = model.handle(event(VIA_INNER));

    assert_eq!(step.result, Ok(Response::Transitioned));
    // The entry behaviors run from the outer to the inner submachine state, and
    // each level runs the effect of its entry point after them.
    assert_eq!(
        step.trace,
        after_dock(&[
            effect("point.inner"),
            entry("Slot"),
            effect("inner.point"),
            entry("Away"),
        ])
    );
    assert_eq!(
        model.configuration().cloned(),
        docked(Configuration::of(&["Slot"]).with_inside(Configuration::of(&["Away"])))
    );
}

#[test]
fn an_entry_point_that_returns_the_initial_target_gives_the_default_entry() {
    let mut through = started(top(middle()));
    let mut by_default = started(top(middle()));

    let through_step = through.handle(event(VIA_INITIAL));
    let default_step = by_default.handle(event(BY_DEFAULT));

    let expected = after_dock(&[
        effect("middle.initial"),
        entry("Shell"),
        effect("shell.initial"),
        entry("Core"),
    ]);

    assert_eq!(through_step.result, Ok(Response::Transitioned));
    assert_eq!(default_step.result, Ok(Response::Transitioned));
    assert_eq!(through_step.trace, expected);
    assert_eq!(default_step.trace, expected);
    assert_eq!(through.configuration(), by_default.configuration());
}
