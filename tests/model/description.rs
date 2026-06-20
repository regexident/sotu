//! The data that describes the transitions and the functions of a machine to
//! the model.
//!
//! The functions of a machine are tables: a handler is a list of rules, and the
//! first rule whose condition matches the event gives the answer.
//!
//! The destinations and the answers are the points where later features extend
//! the description. A new kind of target adds a variant to [`Destination`].

/// The name of a vertex, an effect or an exit point.
pub type Name = &'static str;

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
    /// The exit point with this name.
    Exit(Name),
    /// The terminate pseudostate.
    Terminate,
}

/// A transition segment: a destination and the optional effect and data.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Target {
    pub destination: Destination,
    pub effect: Option<Name>,
    pub data: Option<Data>,
}

impl Target {
    /// Returns the target that names the vertex `name`.
    pub const fn vertex(name: Name) -> Self {
        Self::to(Destination::Vertex(name))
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
        }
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
