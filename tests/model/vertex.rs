//! The vertices of a machine and the description that holds them.
//!
//! A description is a flat list of named vertices. Each vertex names its
//! parent, so the hierarchy is a tree that the model rebuilds when it needs it.
//! A new kind of vertex adds a variant to [`VertexKind`].

use super::description::{Branch, Counting, Name, Reply, Rule, Target};

/// The kind of a vertex.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum VertexKind {
    /// A state without regions. It can hold state-local data.
    Simple,
    /// A state with one region and an initial transition.
    Composite,
    /// A final state. It has no behavior, no handler and no data.
    Final,
    /// A choice pseudostate. It is no state and is never active. It lies in the
    /// region of its parent, or in the top region, and its function returns the
    /// next segment of the transition that reached it.
    Choice,
    /// A leaf that runs a child machine. It has an entry behavior, an exit
    /// behavior, a handler and a completion function like a simple state, but
    /// no data. The child is a machine in its own right with a description of
    /// its own, and the parent never names a state of the child.
    Submachine,
}

/// The child machine of a submachine state.
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Child {
    /// The description of the child. Its vertices, effects and counter are its
    /// own. The names of the child need not differ from the names of the
    /// parent, but a trace shows no difference between them.
    pub description: Description,

    /// The kinds of the events that the event map of the submachine state
    /// projects into the child. The child receives such an event unchanged. The
    /// map does not project any other event, so the handler of the submachine
    /// state receives it.
    pub kinds: Vec<u32>,
}

/// The kind of history that a composite state records.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum HistoryKind {
    /// A restoration enters the direct substate that was active.
    Shallow,
    /// A restoration enters the leaf that was active.
    Deep,
}

/// The history of a composite state.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct History {
    pub kind: HistoryKind,
    /// The target that a restoration enters if the composite state has no
    /// record to restore. Without it, the initial transition of the composite
    /// state runs.
    pub default: Option<Target>,
}

/// A vertex of the machine with the behaviors that it declares.
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Vertex {
    pub name: Name,
    pub kind: VertexKind,
    pub parent: Option<Name>,
    /// Whether the vertex declares an entry behavior.
    pub entry: bool,
    /// Whether the vertex declares an exit behavior.
    pub exit: bool,
    /// Whether the vertex holds state-local data.
    pub data: bool,
    /// The initial transition of a composite state.
    pub initial: Option<Target>,
    /// The history of a composite state. Every other vertex has none.
    pub history: Option<History>,
    /// The completion function, if the vertex declares one.
    pub completion: Option<Vec<Rule>>,
    /// The handler. A final state has none.
    pub handler: Vec<Rule>,
    /// The function of a choice. The first branch that applies gives the
    /// target. Every other vertex has no branches.
    pub branches: Vec<Branch>,
    /// The child of a submachine state. Every other vertex has none.
    pub child: Option<Child>,
    /// The continuation of a submachine state. It has one reply for each exit
    /// point of the child. Every other vertex has none.
    pub replies: Vec<Reply>,
}

impl Vertex {
    fn new(name: Name, kind: VertexKind) -> Self {
        Self {
            name,
            kind,
            parent: None,
            entry: false,
            exit: false,
            data: false,
            initial: None,
            history: None,
            completion: None,
            handler: Vec::new(),
            branches: Vec::new(),
            child: None,
            replies: Vec::new(),
        }
    }

    /// Returns a simple state.
    pub fn simple(name: Name) -> Self {
        Self::new(name, VertexKind::Simple)
    }

    /// Returns a composite state with the initial transition `initial`.
    pub fn composite(name: Name, initial: Target) -> Self {
        Self {
            initial: Some(initial),
            ..Self::new(name, VertexKind::Composite)
        }
    }

    /// Returns a final state.
    pub fn final_state(name: Name) -> Self {
        Self::new(name, VertexKind::Final)
    }

    /// Returns a choice whose function has `branches`. The last branch has to
    /// apply in every case, because a choice function always returns a target.
    pub fn choice(name: Name, branches: impl IntoIterator<Item = Branch>) -> Self {
        Self {
            branches: branches.into_iter().collect(),
            ..Self::new(name, VertexKind::Choice)
        }
    }

    /// Returns a submachine state that runs the machine `description`. The
    /// event map projects the events of the kinds `kinds` into the child.
    pub fn submachine(
        name: Name,
        description: Description,
        kinds: impl IntoIterator<Item = u32>,
    ) -> Self {
        Self {
            child: Some(Child {
                description,
                kinds: kinds.into_iter().collect(),
            }),
            ..Self::new(name, VertexKind::Submachine)
        }
    }

    /// Returns this vertex inside the composite state `parent`.
    pub fn inside(mut self, parent: Name) -> Self {
        self.parent = Some(parent);

        self
    }

    /// Returns this vertex with an entry behavior.
    pub fn with_entry(mut self) -> Self {
        self.entry = true;

        self
    }

    /// Returns this vertex with an exit behavior.
    pub fn with_exit(mut self) -> Self {
        self.exit = true;

        self
    }

    /// Returns this vertex with state-local data.
    pub fn with_data(mut self) -> Self {
        self.data = true;

        self
    }

    /// Returns this vertex with history of the kind `kind` and the default
    /// history target `default`.
    pub fn with_history(mut self, kind: HistoryKind, default: Option<Target>) -> Self {
        self.history = Some(History { kind, default });

        self
    }

    /// Returns this vertex with a completion function that has `rules`.
    pub fn with_completion(mut self, rules: impl IntoIterator<Item = Rule>) -> Self {
        self.completion = Some(rules.into_iter().collect());

        self
    }

    /// Returns this vertex with the reply `reply` appended to its continuation.
    pub fn replying(mut self, reply: Reply) -> Self {
        self.replies.push(reply);

        self
    }

    /// Returns this vertex with the rule `rule` appended to its handler.
    pub fn on(mut self, rule: Rule) -> Self {
        self.handler.push(rule);

        self
    }
}

/// The description of a whole machine.
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Description {
    pub vertices: Vec<Vertex>,
    /// The initial transition of the machine.
    pub initial: Target,
    /// The target that the recovery function returns, if the machine has one.
    pub recovery: Option<Target>,
    /// The effects that change the counter of the machine, and how. An effect
    /// that the list does not name leaves the counter alone.
    pub counting: Vec<(Name, Counting)>,
    /// The entry points of the machine, each with the target that its function
    /// returns. A parent that runs the machine as a child enters it through
    /// one of them instead of through the initial transition.
    pub entry_points: Vec<(Name, Target)>,
}

impl Description {
    /// Returns a description without vertices and with the initial transition
    /// `initial`.
    pub fn new(initial: Target) -> Self {
        Self {
            vertices: Vec::new(),
            initial,
            recovery: None,
            counting: Vec::new(),
            entry_points: Vec::new(),
        }
    }

    /// Returns this description with the entry point `name`, whose function
    /// returns `target`.
    pub fn with_entry_point(mut self, name: Name, target: Target) -> Self {
        self.entry_points.push((name, target));

        self
    }

    /// Returns the target that the function of the entry point `name` returns,
    /// or `None` if the machine has no such entry point.
    pub fn entry_point(&self, name: Name) -> Option<&Target> {
        self.entry_points
            .iter()
            .find(|(entry_point, _)| *entry_point == name)
            .map(|(_, target)| target)
    }

    /// Returns this description in which the effect `effect` changes the
    /// counter of the machine as `counting` says.
    pub fn with_counting(mut self, effect: Name, counting: Counting) -> Self {
        self.counting.push((effect, counting));

        self
    }

    /// Returns this description with the vertex `vertex`.
    pub fn with(mut self, vertex: Vertex) -> Self {
        self.vertices.push(vertex);

        self
    }

    /// Returns this description with a recovery function that returns
    /// `target`.
    pub fn with_recovery(mut self, target: Target) -> Self {
        self.recovery = Some(target);

        self
    }

    /// Returns the vertex `name`, or `None` if the description has none.
    pub fn find(&self, name: Name) -> Option<&Vertex> {
        self.vertices.iter().find(|vertex| vertex.name == name)
    }

    /// Returns the vertex `name`.
    ///
    /// A validated description has every vertex that it names, so a missing
    /// vertex is a defect of the model.
    pub fn vertex(&self, name: Name) -> &Vertex {
        self.find(name)
            .unwrap_or_else(|| panic!("the model has no vertex `{name}`"))
    }

    /// Returns the names from the outermost vertex down to `name`, including
    /// `name`.
    pub fn path(&self, name: Name) -> Vec<Name> {
        let mut path = vec![name];
        let mut current = self.vertex(name);

        while let Some(parent) = current.parent {
            path.push(parent);
            current = self.vertex(parent);
        }

        path.reverse();

        path
    }

    /// Returns `true` if `outer` contains `inner` and is not `inner`.
    pub fn properly_contains(&self, outer: Name, inner: Name) -> bool {
        let path = self.path(inner);

        path[..path.len() - 1].contains(&outer)
    }
}
