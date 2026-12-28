//! The data that describes the transitions and the functions of a machine to
//! the model.
//!
//! The functions of a machine are tables: a handler is a list of rules, and the
//! first rule whose condition matches the event gives the answer. A choice
//! function is a list of branches in the same way.
//!
//! The destinations and the answers are the points where later features extend
//! the description. A new kind of target adds a variant to [`Destination`].

/// The name of a vertex, an effect or an exit point.
pub type Name = &'static str;

/// What a call of an effect does to the counter of the machine.
///
/// The counter is the data of the machine that the choice functions read. It
/// starts at zero and keeps its value across `reset` and `start_at`. An effect
/// that fails changes nothing.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Counting {
    /// The counter becomes zero.
    Clear,
    /// The counter grows by this amount.
    Add(u32),
}

/// The value of the state-local data that a target gives to a state.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Data {
    /// A value that the description fixes.
    Fixed(u32),
    /// The payload bits of the event that the machine handles.
    Payload,
}

/// The vertex or pseudostate at the end of a transition.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Destination {
    /// The vertex with this name.
    Vertex(Name),
    /// The history of the composite state with this name. The history lies in
    /// the region of that composite state.
    History(Name),
    /// The exit point with this name.
    Exit(Name),
    /// The terminate pseudostate.
    Terminate,
}

impl Destination {
    /// Returns the name of the vertex that the destination names, or `None` for
    /// an exit point and for terminate. The name of a history destination is
    /// the name of its composite state.
    pub const fn named(self) -> Option<Name> {
        match self {
            Self::Vertex(name) | Self::History(name) => Some(name),
            Self::Exit(_) | Self::Terminate => None,
        }
    }
}

/// A transition segment: a destination and the optional effect, data and entry
/// point.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Target {
    pub destination: Destination,
    pub effect: Option<Name>,
    pub data: Option<Data>,

    /// The entry point of the child through which the segment enters the
    /// submachine state that the destination names. Only the destination
    /// `Vertex` of a submachine state has one. Without it, the segment enters
    /// the child by default.
    pub entry_point: Option<Name>,

    /// Set in the target that a deep history makes for a recorded submachine
    /// state. The segment then enters the child of the state at its record.
    pub restored: bool,
}

impl Target {
    /// Returns the target that names the vertex `name`.
    pub const fn vertex(name: Name) -> Self {
        Self::to(Destination::Vertex(name))
    }

    /// Returns the target that names the history of the composite state
    /// `name`.
    pub const fn history(name: Name) -> Self {
        Self::to(Destination::History(name))
    }

    /// Returns the target that names the exit point `name`.
    pub const fn exit(name: Name) -> Self {
        Self::to(Destination::Exit(name))
    }

    /// Returns the target that names the terminate pseudostate.
    pub const fn terminate() -> Self {
        Self::to(Destination::Terminate)
    }

    const fn to(destination: Destination) -> Self {
        Self {
            destination,
            effect: None,
            data: None,
            entry_point: None,
            restored: false,
        }
    }

    /// Returns this target as one that restores the submachine state that it
    /// names.
    pub const fn restored(mut self) -> Self {
        self.restored = true;

        self
    }

    /// Returns this target with the entry point `name` of the child of the
    /// submachine state that it names.
    pub const fn via(mut self, name: Name) -> Self {
        self.entry_point = Some(name);

        self
    }

    /// Returns this target with the effect `name`.
    pub const fn with_effect(mut self, name: Name) -> Self {
        self.effect = Some(name);

        self
    }

    /// Returns this target with the data `data` for the state that it names.
    pub const fn with_data(mut self, data: Data) -> Self {
        self.data = Some(data);

        self
    }
}

/// The answer of a handler or a completion function.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Answer {
    Unhandled,
    Handled,
    Defer,
    Transition(Target),
    LocalTransition(Target),
}

/// An event that a machine handles. The kind selects the rules, and the
/// payload bits steer the conditions of the rules.
#[derive(Default, Copy, Clone, Eq, PartialEq, Debug)]
pub struct Event {
    pub kind: u32,
    pub bits: u32,
}

/// The condition under which a rule applies.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Condition {
    /// The kind of the event, or `None` for every kind.
    pub kind: Option<u32>,
    /// The payload bits that must be set.
    pub bits_set: u32,
    /// The payload bits that must be clear.
    pub bits_clear: u32,
}

impl Condition {
    /// The condition that every event meets.
    pub const ANY: Self = Self {
        kind: None,
        bits_set: 0,
        bits_clear: 0,
    };

    /// Returns the condition that an event of the kind `kind` meets.
    pub const fn of_kind(kind: u32) -> Self {
        Self {
            kind: Some(kind),
            ..Self::ANY
        }
    }

    /// Returns this condition and the requirement that the bits `mask` are set.
    pub const fn with_bits_set(mut self, mask: u32) -> Self {
        self.bits_set = mask;

        self
    }

    /// Returns this condition and the requirement that the bits `mask` are
    /// clear.
    pub const fn with_bits_clear(mut self, mask: u32) -> Self {
        self.bits_clear = mask;

        self
    }

    /// Returns `true` if `event` meets this condition.
    pub fn matches(&self, event: &Event) -> bool {
        self.kind.is_none_or(|kind| kind == event.kind)
            && event.bits & self.bits_set == self.bits_set
            && event.bits & self.bits_clear == 0
    }
}

/// One line of a handler or of a completion function.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Rule {
    pub when: Condition,
    /// The amount that the function adds to the data of its state before it
    /// answers. It is zero for a function that does not change the data.
    pub bump: u32,
    pub answer: Answer,
}

impl Rule {
    /// Returns the rule that gives `answer` for every event.
    pub const fn always(answer: Answer) -> Self {
        Self::if_met(Condition::ANY, answer)
    }

    /// Returns the rule that gives `answer` for the events of the kind `kind`.
    pub const fn on_kind(kind: u32, answer: Answer) -> Self {
        Self::if_met(Condition::of_kind(kind), answer)
    }

    /// Returns the rule that gives `answer` for the events that meet `when`.
    pub const fn if_met(when: Condition, answer: Answer) -> Self {
        Self {
            when,
            bump: 0,
            answer,
        }
    }

    /// Returns this rule with the data bump `amount`.
    pub const fn bumping(mut self, amount: u32) -> Self {
        self.bump = amount;

        self
    }
}

/// One line of the continuation of a submachine state: the target of the
/// parent that the continuation gives if the child leaves through the exit point
/// `exit_point`.
///
/// A continuation is a pure mapping. It reads no event and no data, it cannot
/// fail, and it always gives a target. A decision at run time is a target that
/// is a choice.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Reply {
    pub exit_point: Name,
    pub target: Target,
}

impl Reply {
    /// Returns the reply that maps the exit point `exit_point` to `target`.
    pub const fn to(exit_point: Name, target: Target) -> Self {
        Self { exit_point, target }
    }
}

/// One line of a choice function: the target that the function returns if the
/// event meets the condition and the counter of the machine is high enough.
///
/// A choice reads the payload bits of the event that the machine handles, and
/// it reads the counter that the effects of the machine change.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Branch {
    pub when: Condition,
    /// The least value of the counter for which the branch applies.
    pub counter_at_least: u32,
    pub target: Target,
}

impl Branch {
    /// Returns the branch that returns `target` in every case.
    pub const fn to(target: Target) -> Self {
        Self {
            when: Condition::ANY,
            counter_at_least: 0,
            target,
        }
    }

    /// Returns this branch with the condition `when` on the event.
    pub const fn if_met(mut self, when: Condition) -> Self {
        self.when = when;

        self
    }

    /// Returns this branch with the requirement that the counter is at least
    /// `least`.
    pub const fn with_counter_at_least(mut self, least: u32) -> Self {
        self.counter_at_least = least;

        self
    }

    /// Returns `true` if the branch applies to `event` and `counter`.
    pub fn applies(&self, event: &Event, counter: u32) -> bool {
        self.when.matches(event) && counter >= self.counter_at_least
    }

    /// Returns `true` if the branch applies in every case.
    pub fn is_default(&self) -> bool {
        self.when == Condition::ANY && self.counter_at_least == 0
    }
}
