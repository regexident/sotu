//! The description of a parent with two submachine states of one child
//! machine, for the scenarios of submachine states.
//!
//! ```plain
//! parent (initial: Idle)            child (initial: history of Region,
//!                                          effect "child.initial")
//!   Group (shallow history,           Region (shallow history, default Leaf)
//!          default Held)                Leaf
//!     Held                              Side
//!     DockA: submachine state         Idle
//!   Idle                              Done (final)
//!   DockB: submachine state
//! ```
//!
//! `DockA` completes into `Idle` with the effect `a.completed`, and `DockB` has
//! no completion function. The two docks have the same child description. Their
//! event kinds differ: the event map of `DockA` projects the kinds that start at
//! [`A`], and the event map of `DockB` projects the kinds that start at [`B`].
//!
//! Every state that can have an entry or an exit behavior has both. The
//! handlers answer the event kinds of this module and nothing else. A scenario
//! changes the parent and the children with [`Dock`] and [`Child`], and makes a
//! behavior fail with `Model::arm`.

use crate::model::{Answer, Description, Event, HistoryKind, Model, Rule, Target, Vertex};

// MARK: Event kinds

/// The first event kind that the event map of `DockA` projects.
pub const A: u32 = 0;

/// The first event kind that the event map of `DockB` projects.
pub const B: u32 = 20;

/// The offsets of the event kinds of the child, from [`A`] or [`B`].
pub mod child {
    /// Handled by every state of the child that handles events.
    pub const COMMON: u32 = 0;

    /// Handled by `Leaf`.
    pub const WINNER_LEAF: u32 = 1;

    /// Handled by `Region`.
    pub const WINNER_REGION: u32 = 2;

    /// Handled by the submachine state that holds the child.
    pub const WINNER_DOCK: u32 = 3;

    /// Handled by `Group`, for the child of `DockA`.
    pub const WINNER_GROUP: u32 = 4;

    /// Answered with a transition by `Leaf` and by `Region`. `DockA` and
    /// `Group` answer it with a transition too.
    pub const CONFLICT: u32 = 5;

    /// `Leaf` goes to `Side`.
    pub const STEP: u32 = 6;

    /// `Leaf` goes to `Done`.
    pub const FINISH: u32 = 7;

    /// `Leaf` goes to the terminate pseudostate.
    pub const STOP: u32 = 8;

    /// `Leaf` defers the event.
    pub const WAIT: u32 = 9;

    /// `Leaf` goes to `Side` with an effect that a scenario makes fail.
    pub const BREAK: u32 = 10;

    /// The number of kinds that an event map projects.
    pub const COUNT: u32 = 11;
}

/// Handled by the submachine state that is active.
pub const DOCK_ONLY: u32 = 40;

/// Handled by `Group`.
pub const GROUP_ONLY: u32 = 41;

/// `Group` goes to `Idle`.
pub const LEAVE: u32 = 42;

/// Every state except `Group` goes to `DockA`.
pub const TO_A: u32 = 43;

/// Every state except `Group` goes to `DockB`.
pub const TO_B: u32 = 44;

/// Every state except `Group` goes to the history of `Group`.
pub const TO_GROUP_HISTORY: u32 = 45;

/// Handled by no state.
pub const STRAY: u32 = 46;

/// Returns the event of the kind `kind` without payload bits.
pub fn event(kind: u32) -> Event {
    Event { kind, bits: 0 }
}

/// Returns the event of the child of `DockA` with the offset `offset`.
pub fn a(offset: u32) -> Event {
    event(A + offset)
}

/// Returns the event of the child of `DockB` with the offset `offset`.
pub fn b(offset: u32) -> Event {
    event(B + offset)
}

// MARK: Rules

/// Returns the rule that handles the kind `kind`.
fn handles(kind: u32) -> Rule {
    Rule::on_kind(kind, Answer::Handled)
}

/// Returns the rule that goes to `target` on the kind `kind`.
fn goes(kind: u32, target: Target) -> Rule {
    Rule::on_kind(kind, Answer::Transition(target))
}

/// Returns `vertex` with the rules that make it handle each of `kinds`.
fn handling(vertex: Vertex, kinds: &[u32]) -> Vertex {
    kinds
        .iter()
        .fold(vertex, |vertex, &kind| vertex.on(handles(kind)))
}

// MARK: Child

/// The options of a child of a dock.
#[derive(Clone, Debug)]
pub struct Child {
    base: u32,
    leaf_completion: Option<Answer>,
    side_completion: bool,
    recovery: Option<Target>,
}

impl Child {
    /// Returns the child that answers the event kinds from `base` on.
    pub fn new(base: u32) -> Self {
        Self {
            base,
            leaf_completion: None,
            side_completion: false,
            recovery: None,
        }
    }

    /// Returns this child in which `Leaf` completes into `Done` right after its
    /// entry.
    pub fn quick(mut self) -> Self {
        self.leaf_completion = Some(Answer::Transition(
            Target::vertex("Done").with_effect("child.finish"),
        ));

        self
    }

    /// Returns this child in which the completion function of `Leaf` goes to the
    /// terminate pseudostate.
    pub fn stopping_on_completion(mut self) -> Self {
        self.leaf_completion = Some(Answer::Transition(
            Target::terminate().with_effect("child.stop"),
        ));

        self
    }

    /// Returns this child in which `Leaf` has a completion function that
    /// answers `Unhandled`, so that a scenario can make it fail.
    pub fn with_leaf_completion(mut self) -> Self {
        self.leaf_completion = Some(Answer::Unhandled);

        self
    }

    /// Returns this child in which `Side` has a completion function that
    /// answers `Unhandled`, so that a scenario can make it fail.
    pub fn with_side_completion(mut self) -> Self {
        self.side_completion = true;

        self
    }

    /// Returns this child with a recovery function that returns `target`.
    pub fn recovering(mut self, target: Target) -> Self {
        self.recovery = Some(target);

        self
    }

    /// Returns the kind that has the offset `offset`.
    fn kind(&self, offset: u32) -> u32 {
        self.base + offset
    }

    /// Returns the description of the child.
    pub fn describe(&self) -> Description {
        let mut leaf = Vertex::simple("Leaf")
            .inside("Region")
            .with_entry()
            .with_exit()
            .on(handles(self.kind(child::COMMON)))
            .on(handles(self.kind(child::WINNER_LEAF)))
            .on(goes(
                self.kind(child::CONFLICT),
                Target::vertex("Side").with_effect("child.conflict"),
            ))
            .on(goes(
                self.kind(child::STEP),
                Target::vertex("Side").with_effect("child.step"),
            ))
            .on(goes(
                self.kind(child::FINISH),
                Target::vertex("Done").with_effect("child.finish"),
            ))
            .on(goes(
                self.kind(child::STOP),
                Target::terminate().with_effect("child.stop"),
            ))
            .on(Rule::on_kind(self.kind(child::WAIT), Answer::Defer))
            .on(goes(
                self.kind(child::BREAK),
                Target::vertex("Side").with_effect("fail"),
            ));
        let mut side = Vertex::simple("Side")
            .inside("Region")
            .with_entry()
            .with_exit();
        let region = Vertex::composite("Region", Target::vertex("Leaf"))
            .with_history(HistoryKind::Shallow, Some(Target::vertex("Leaf")))
            .with_entry()
            .with_exit()
            .on(handles(self.kind(child::COMMON)))
            .on(handles(self.kind(child::WINNER_REGION)))
            .on(goes(
                self.kind(child::CONFLICT),
                Target::vertex("Idle").with_effect("region.conflict"),
            ));

        if let Some(answer) = self.leaf_completion {
            leaf = leaf.with_completion([Rule::always(answer)]);
        }

        if self.side_completion {
            side = side.with_completion([Rule::always(Answer::Unhandled)]);
        }

        let mut description =
            Description::new(Target::history("Region").with_effect("child.initial"))
                .with(region)
                .with(leaf)
                .with(side)
                .with(Vertex::simple("Idle").with_entry().with_exit())
                .with(Vertex::final_state("Done"));

        if let Some(target) = self.recovery {
            description = description.with_recovery(target);
        }

        description
    }

    /// Returns the kinds that the event map of a dock projects into the child.
    fn projected(&self) -> Vec<u32> {
        (0..child::COUNT).map(|offset| self.kind(offset)).collect()
    }
}

// MARK: Parent

/// The parent with its two docks.
#[derive(Clone, Debug)]
pub struct Dock {
    a: Child,
    b: Child,
    recovering: bool,
}

impl Dock {
    /// Returns the parent whose docks have the default children and whose
    /// machine has no recovery function.
    pub fn new() -> Self {
        Self {
            a: Child::new(A),
            b: Child::new(B),
            recovering: false,
        }
    }

    /// Returns this parent in which the child of `DockA` is `child`.
    pub fn with_a(mut self, child: Child) -> Self {
        self.a = child;

        self
    }

    /// Returns this parent in which the child of `DockB` is `child`.
    pub fn with_b(mut self, child: Child) -> Self {
        self.b = child;

        self
    }

    /// Returns this parent with a recovery function that enters `Idle`.
    pub fn recovering(mut self) -> Self {
        self.recovering = true;

        self
    }

    /// Returns `vertex` with the rules that each state except `Group` has for
    /// the events that leave a state.
    fn routed(vertex: Vertex) -> Vertex {
        vertex
            .on(goes(TO_A, Target::vertex("DockA").with_effect("to_a")))
            .on(goes(TO_B, Target::vertex("DockB").with_effect("to_b")))
            .on(goes(
                TO_GROUP_HISTORY,
                Target::history("Group").with_effect("to_group"),
            ))
    }

    /// Returns the description of the parent.
    pub fn describe(&self) -> Description {
        let group = handling(
            Vertex::composite("Group", Target::vertex("Held"))
                .with_history(HistoryKind::Shallow, Some(Target::vertex("Held")))
                .with_entry()
                .with_exit(),
            &[GROUP_ONLY, A + child::COMMON, A + child::WINNER_GROUP],
        )
        .on(goes(LEAVE, Target::vertex("Idle").with_effect("leave")))
        .on(goes(
            A + child::CONFLICT,
            Target::vertex("Idle").with_effect("group.conflict"),
        ));
        let dock_a = handling(
            Vertex::submachine("DockA", self.a.describe(), self.a.projected())
                .inside("Group")
                .with_entry()
                .with_exit()
                .with_completion([Rule::always(Answer::Transition(
                    Target::vertex("Idle").with_effect("a.completed"),
                ))]),
            &[
                DOCK_ONLY,
                A + child::COMMON,
                A + child::STEP,
                A + child::WINNER_DOCK,
            ],
        )
        .on(goes(
            A + child::CONFLICT,
            Target::vertex("Idle").with_effect("a.conflict"),
        ));
        let dock_b = handling(
            Vertex::submachine("DockB", self.b.describe(), self.b.projected())
                .with_entry()
                .with_exit(),
            &[
                DOCK_ONLY,
                B + child::COMMON,
                B + child::STEP,
                B + child::WINNER_DOCK,
            ],
        );
        let held = Vertex::simple("Held")
            .inside("Group")
            .with_entry()
            .with_exit();
        let mut description = Description::new(Target::vertex("Idle"))
            .with(Self::routed(
                Vertex::simple("Idle").with_entry().with_exit(),
            ))
            .with(group)
            .with(Self::routed(held))
            .with(Self::routed(dock_a))
            .with(Self::routed(dock_b));

        if self.recovering {
            description = description.with_recovery(Target::vertex("Idle"));
        }

        description
    }

    /// Returns the model of the parent, which is not initialized.
    pub fn model(&self) -> Model {
        Model::new(self.describe())
    }

    /// Returns the initialized model. The trace of the initial transition is
    /// not part of it, so that the trace of a scenario starts with its first
    /// event.
    pub fn started(&self) -> Model {
        let mut model = self.model();
        let step = model.init();

        assert_eq!(step.result, Ok(()), "the initial transition fails");

        model
    }

    /// Returns the initialized model after `events`, each of which must
    /// succeed.
    pub fn started_after(&self, events: &[Event]) -> Model {
        let mut model = self.started();

        for &event in events {
            let step = model.handle(event);

            assert!(step.result.is_ok(), "{event:?} fails: {step:?}");
        }

        model
    }
}
