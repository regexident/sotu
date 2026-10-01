//! The description of one hierarchy for many scenarios.
//!
//! ```plain
//! top region
//!   Idle
//!   Done (final)
//!   Outer (composite)
//!     Inner (composite)
//!       Deep
//!       Beside
//!     Shallow
//!   Side (composite)
//!     Aux
//!     Finished (final)
//! ```
//!
//! Every state has an entry and an exit behavior. The initial transition of
//! `Outer` goes to `Inner` with the effect `OuterInitial`, the initial
//! transition of `Inner` goes to `Deep` with the effect `InnerInitial`, and the
//! initial transition of `Side` goes to `Aux`.
//!
//! An event is a script: it lists the answer of each state that answers.
//! A state that the script does not list answers `Unhandled`. A scenario that
//! needs a choice adds it with [`Rig::with`].

use crate::model::{
    Answer, Call, Configuration, Counting, Description, Event, Failure, History, HistoryKind,
    Model, Name, Response, Rule, Step, Target, Vertex,
};

/// The effect that most transitions carry.
pub const TAKEN: Name = "Taken";

/// A hierarchy with scripted events, before the model starts.
pub struct Rig {
    description: Description,
    next_kind: u32,
}

impl Rig {
    /// Returns the hierarchy whose initial transition is `initial`.
    pub fn new(initial: Target) -> Self {
        let description = Description::new(initial)
            .with(Vertex::simple("Idle").with_entry().with_exit())
            .with(Vertex::final_state("Done"))
            .with(
                Vertex::composite("Outer", Target::vertex("Inner").with_effect("OuterInitial"))
                    .with_entry()
                    .with_exit(),
            )
            .with(
                Vertex::composite("Inner", Target::vertex("Deep").with_effect("InnerInitial"))
                    .inside("Outer")
                    .with_entry()
                    .with_exit(),
            )
            .with(
                Vertex::simple("Deep")
                    .inside("Inner")
                    .with_entry()
                    .with_exit(),
            )
            .with(
                Vertex::simple("Beside")
                    .inside("Inner")
                    .with_entry()
                    .with_exit(),
            )
            .with(
                Vertex::simple("Shallow")
                    .inside("Outer")
                    .with_entry()
                    .with_exit(),
            )
            .with(
                Vertex::composite("Side", Target::vertex("Aux"))
                    .with_entry()
                    .with_exit(),
            )
            .with(
                Vertex::simple("Aux")
                    .inside("Side")
                    .with_entry()
                    .with_exit(),
            )
            .with(Vertex::final_state("Finished").inside("Side"));

        Self {
            description,
            next_kind: 0,
        }
    }

    /// Returns this hierarchy with a completion function on `name` that gives
    /// `answer`.
    pub fn completing(mut self, name: Name, answer: Answer) -> Self {
        self.vertex_mut(name).completion = Some(vec![Rule::always(answer)]);

        self
    }

    /// Returns this hierarchy with `target` as the initial transition of the
    /// composite state `name`.
    pub fn with_initial_of(mut self, name: Name, target: Target) -> Self {
        self.vertex_mut(name).initial = Some(target);

        self
    }

    /// Returns this hierarchy in which the composite state `name` records
    /// history of the kind `kind`, with the default history target `default`.
    pub fn with_history_of(
        mut self,
        name: Name,
        kind: HistoryKind,
        default: Option<Target>,
    ) -> Self {
        self.vertex_mut(name).history = Some(History { kind, default });

        self
    }

    /// Returns this hierarchy with a recovery function that returns `target`.
    pub fn recovering(mut self, target: Target) -> Self {
        self.description.recovery = Some(target);

        self
    }

    /// Returns this hierarchy with the vertex `vertex`, for example a choice.
    pub fn with(mut self, vertex: Vertex) -> Self {
        self.description.vertices.push(vertex);

        self
    }

    /// Returns this hierarchy in which the effect `effect` changes the counter
    /// of the machine as `counting` says.
    pub fn counting(mut self, effect: Name, counting: Counting) -> Self {
        self.description.counting.push((effect, counting));

        self
    }

    /// Returns the event whose answers are `script`.
    pub fn event(&mut self, script: &[(Name, Answer)]) -> Event {
        let kind = self.next_kind;

        self.next_kind += 1;

        for &(name, answer) in script {
            self.vertex_mut(name)
                .handler
                .push(Rule::on_kind(kind, answer));
        }

        Event { kind, bits: 0 }
    }

    /// Returns the model of the hierarchy, which is not initialized.
    pub fn model(self) -> Model {
        Model::new(self.description)
    }

    /// Returns the initialized model and the trace of the initial transition.
    pub fn initialized(self) -> (Model, Vec<Call>) {
        let mut model = self.model();
        let step = model.init();

        assert_eq!(step.result, Ok(()), "the initial transition fails");

        (model, step.trace)
    }

    /// Returns the initialized model. The trace of the initial transition is
    /// not part of it, so that the trace of a test starts with its first event.
    pub fn started(self) -> Model {
        self.initialized().0
    }

    /// Returns the model that fails on `call`, initialized. The initial
    /// transition does not call `call`.
    pub fn started_failing_on(self, call: Call) -> Model {
        let mut model = self.model();

        model.arm(call);

        let step = model.init();

        assert_eq!(step.result, Ok(()), "the initial transition calls {call:?}");

        model
    }

    fn vertex_mut(&mut self, name: Name) -> &mut Vertex {
        self.description
            .vertices
            .iter_mut()
            .find(|vertex| vertex.name == name)
            .unwrap_or_else(|| panic!("the hierarchy has no vertex `{name}`"))
    }
}

/// Starts the hierarchy in `initial`, sends it an event in which only `source`
/// answers with `answer`, and returns the model and the result of the event.
pub fn run_one(initial: Target, source: Name, answer: Answer) -> (Model, Step<Response, Failure>) {
    let mut rig = Rig::new(initial);
    let event = rig.event(&[(source, answer)]);
    let mut model = rig.started();
    let step = model.handle(event);

    (model, step)
}

/// Returns the entry of a call of the handler of `name`.
pub fn event(name: Name) -> Call {
    Call::event(name)
}

/// Returns the entry of a call of the entry behavior of `name`.
pub fn entry(name: Name) -> Call {
    Call::entry(name)
}

/// Returns the entry of a call of the exit behavior of `name`.
pub fn exit(name: Name) -> Call {
    Call::exit(name)
}

/// Returns the entry of a call of the completion function of `name`.
pub fn completion(name: Name) -> Call {
    Call::completion(name)
}

/// Returns the entry of a call of the effect function with the effect `name`.
pub fn effect(name: Name) -> Call {
    Call::effect(name)
}

/// Returns the configuration whose active states are `names`.
pub fn active(names: &[Name]) -> Option<Configuration> {
    Some(Configuration::of(names))
}

/// Returns the initial target that enters `Outer` with the effect `Start`.
pub fn to_outer() -> Target {
    Target::vertex("Outer").with_effect("Start")
}

/// Returns the initial target that enters `Deep` with the effect `Start`.
pub fn to_deep() -> Target {
    Target::vertex("Deep").with_effect("Start")
}

/// Returns the entry of a call of the function of the choice `name`.
pub fn choice(name: Name) -> Call {
    Call::choice(name)
}

/// Returns the answer of a state that transitions to `name` with the effect
/// `Taken`.
pub fn to(name: Name) -> Answer {
    Answer::Transition(Target::vertex(name).with_effect(TAKEN))
}

/// Returns the answer of a state that transitions to `name` without an effect.
pub fn to_plain(name: Name) -> Answer {
    Answer::Transition(Target::vertex(name))
}
