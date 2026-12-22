//! The check that the model can execute a description.
//!
//! The model never has to decide what an inconsistent description means. It
//! rejects it before the first run, so a failure shows up as a clear message
//! at the time the test builds its model.

use super::description::{Answer, Destination, Name, Rule, Target};
use super::inconsistency::Inconsistency;
use super::vertex::{Description, Vertex, VertexKind};

impl Vertex {
    /// Returns the targets that the completion function of the vertex answers.
    fn completion_targets(&self) -> impl Iterator<Item = &Target> {
        self.completion
            .iter()
            .flatten()
            .filter_map(|rule| match &rule.answer {
                Answer::Transition(target) | Answer::LocalTransition(target) => Some(target),
                Answer::Unhandled | Answer::Handled | Answer::Defer => None,
            })
    }
}

impl Description {
    /// Checks that the model can execute this description.
    ///
    /// # Errors
    ///
    /// Returns the first [`Inconsistency`] that the check finds.
    pub fn validate(&self) -> Result<(), Inconsistency> {
        self.check_names()?;
        self.check_hierarchy()?;

        for vertex in &self.vertices {
            self.check_vertex(vertex)?;
        }

        self.check_target("the machine", &self.initial)?;

        if let Some(target) = &self.recovery {
            self.check_target("the recovery function", target)?;
        }

        self.check_entry_points()?;

        Ok(())
    }

    /// Checks that the entry points have distinct names and that none of them
    /// goes to an exit point. The model defines no exit point for the entry of
    /// a child, because the parent has no continuation to apply at that moment.
    fn check_entry_points(&self) -> Result<(), Inconsistency> {
        for (index, (name, target)) in self.entry_points.iter().enumerate() {
            let repeated = self.entry_points[..index]
                .iter()
                .any(|(earlier, _)| earlier == name);

            if repeated {
                return Err(Inconsistency::DuplicateEntryPoint(name));
            }

            self.check_target("an entry point", target)?;

            if matches!(target.destination, Destination::Exit(_)) {
                return Err(Inconsistency::EntryPointToExitPoint(name));
            }
        }

        Ok(())
    }

    fn check_names(&self) -> Result<(), Inconsistency> {
        for (index, vertex) in self.vertices.iter().enumerate() {
            let repeated = self.vertices[..index]
                .iter()
                .any(|earlier| earlier.name == vertex.name);

            if repeated {
                return Err(Inconsistency::DuplicateName(vertex.name));
            }
        }

        Ok(())
    }

    /// Checks that every parent exists and is a composite state, and that the
    /// parents do not form a cycle.
    fn check_hierarchy(&self) -> Result<(), Inconsistency> {
        for vertex in &self.vertices {
            let Some(parent) = vertex.parent else {
                continue;
            };
            let Some(found) = self.find(parent) else {
                return Err(Inconsistency::UnknownVertex {
                    user: vertex.name,
                    name: parent,
                });
            };

            if found.kind != VertexKind::Composite {
                return Err(Inconsistency::ParentNotComposite {
                    vertex: vertex.name,
                    parent,
                });
            }
        }

        for vertex in &self.vertices {
            let mut current = vertex;

            // A chain of parents without a cycle is shorter than the number of
            // vertices.
            for _ in 0..=self.vertices.len() {
                let Some(parent) = current.parent else {
                    break;
                };

                current = self.vertex(parent);
            }

            if current.parent.is_some() {
                return Err(Inconsistency::ParentCycle(vertex.name));
            }
        }

        Ok(())
    }

    fn check_vertex(&self, vertex: &Vertex) -> Result<(), Inconsistency> {
        let name = vertex.name;

        if vertex.kind != VertexKind::Choice && !vertex.branches.is_empty() {
            return Err(Inconsistency::BranchesOutsideChoice(name));
        }

        if vertex.kind != VertexKind::Composite && vertex.history.is_some() {
            return Err(Inconsistency::HistoryOutsideComposite(name));
        }

        if (vertex.kind == VertexKind::Submachine) != vertex.child.is_some() {
            return Err(Inconsistency::ChildMismatch(name));
        }

        if vertex.kind != VertexKind::Submachine && !vertex.replies.is_empty() {
            return Err(Inconsistency::RepliesOutsideSubmachine(name));
        }

        match vertex.kind {
            VertexKind::Simple => {
                if vertex.initial.is_some() {
                    return Err(Inconsistency::InitialOutsideComposite(name));
                }
            }
            VertexKind::Submachine => {
                if vertex.initial.is_some() {
                    return Err(Inconsistency::InitialOutsideComposite(name));
                }

                if vertex.data {
                    return Err(Inconsistency::DataOutsideSimpleState(name));
                }

                self.check_child(vertex)?;
            }
            VertexKind::Composite => {
                if vertex.data {
                    return Err(Inconsistency::DataOutsideSimpleState(name));
                }

                let Some(initial) = &vertex.initial else {
                    return Err(Inconsistency::MissingInitial(name));
                };

                self.check_target(name, initial)?;

                if let Some(target) = initial.destination.named()
                    && !self.properly_contains(name, target)
                {
                    return Err(Inconsistency::InitialTargetOutside {
                        composite: name,
                        target,
                    });
                }

                if let Some(default) = vertex.history.and_then(|history| history.default) {
                    self.check_target(name, &default)?;

                    if let Some(target) = default.destination.named()
                        && !self.properly_contains(name, target)
                    {
                        return Err(Inconsistency::DefaultHistoryOutside {
                            composite: name,
                            target,
                        });
                    }
                }
            }
            VertexKind::Final => {
                let has_behavior = vertex.entry
                    || vertex.exit
                    || vertex.data
                    || vertex.initial.is_some()
                    || vertex.completion.is_some()
                    || !vertex.handler.is_empty();

                if has_behavior {
                    return Err(Inconsistency::FinalStateWithBehavior(name));
                }
            }
            VertexKind::Choice => self.check_choice(vertex)?,
        }

        for rule in &vertex.handler {
            self.check_rule(vertex, rule, true)?;
        }

        for rule in vertex.completion.iter().flatten() {
            self.check_rule(vertex, rule, false)?;
        }

        Ok(())
    }

    /// Checks that the child of a submachine state is a description that the
    /// model can execute, and that it leaves through an exit point only in a
    /// transition that the child runs for an event: a transition that a handler
    /// selects, a choice, a completion function, and the continuation of one of
    /// its own submachine states.
    ///
    /// The model does not define an exit point in the entry of the child, which
    /// the parent runs without a continuation to apply, nor in its recovery.
    /// The entry of the child is its initial transition or an entry point, with
    /// the choices and the completion transitions that follow it. The check
    /// refuses the descriptions where one of these can end at an exit point,
    /// and the initial transitions and default history targets of composite
    /// states that name one.
    fn check_child(&self, vertex: &Vertex) -> Result<(), Inconsistency> {
        let Some(child) = &vertex.child else {
            return Err(Inconsistency::ChildMismatch(vertex.name));
        };

        child.description.validate()?;

        let leaves_in_entry = child
            .description
            .unselected_targets()
            .any(|target| matches!(target.destination, Destination::Exit(_)))
            || child.description.entry_reaches_exit_point();

        if leaves_in_entry {
            return Err(Inconsistency::ExitPointInChild(vertex.name));
        }

        for (index, reply) in vertex.replies.iter().enumerate() {
            if !child
                .description
                .exit_points()
                .any(|name| name == reply.exit_point)
            {
                return Err(Inconsistency::UnknownExitPoint {
                    state: vertex.name,
                    exit_point: reply.exit_point,
                });
            }

            let repeated = vertex.replies[..index]
                .iter()
                .any(|earlier| earlier.exit_point == reply.exit_point);

            if repeated {
                return Err(Inconsistency::RepeatedExitPoint {
                    state: vertex.name,
                    exit_point: reply.exit_point,
                });
            }

            self.check_target(vertex.name, &reply.target)?;
        }

        // The continuation is a function without a default, so it maps every
        // exit point that the child can leave through.
        for exit_point in child.description.exit_points() {
            let mapped = vertex
                .replies
                .iter()
                .any(|reply| reply.exit_point == exit_point);

            if !mapped {
                return Err(Inconsistency::UnmappedExitPoint {
                    state: vertex.name,
                    exit_point,
                });
            }
        }

        Ok(())
    }

    /// Returns the names of the exit points that the description names.
    fn exit_points(&self) -> impl Iterator<Item = Name> {
        self.targets()
            .filter_map(|target| match target.destination {
                Destination::Exit(name) => Some(name),
                Destination::Vertex(_) | Destination::History(_) | Destination::Terminate => None,
            })
    }

    /// Returns the targets that no handler, choice, completion function or
    /// continuation selects: the initial target, the recovery target, and the
    /// initial targets and the default history targets of the composite states.
    fn unselected_targets(&self) -> impl Iterator<Item = &Target> {
        let vertices = self.vertices.iter().flat_map(|vertex| {
            let default = vertex
                .history
                .as_ref()
                .and_then(|history| history.default.as_ref());

            vertex.initial.iter().chain(default)
        });

        std::iter::once(&self.initial)
            .chain(self.recovery.as_ref())
            .chain(vertices)
    }

    /// Returns `true` if the entry of the machine as a child, or its recovery,
    /// can end at an exit point.
    ///
    /// The entry and the recovery start at the initial target, an entry point or
    /// the recovery target. A submachine state of the machine whose child
    /// recovers into a final state of its top region completes during the
    /// recovery of that child, so its completion transition goes on in the same
    /// way.
    fn entry_reaches_exit_point(&self) -> bool {
        let entry = std::iter::once(&self.initial)
            .chain(self.recovery.as_ref())
            .chain(self.entry_points.iter().map(|(_, target)| target))
            .collect();
        let recovering_child = self
            .vertices
            .iter()
            .filter(|vertex| {
                vertex
                    .child
                    .as_ref()
                    .is_some_and(|child| child.description.recovery.is_some())
            })
            .flat_map(Vertex::completion_targets)
            .collect();

        self.reaches_exit_point(entry) || self.reaches_exit_point(recovering_child)
    }

    /// Returns `true` if a transition to one of the `targets` can end at an exit
    /// point.
    ///
    /// The transition enters the target, runs the initial transition of a
    /// composite state that the target enters, runs a choice that the target
    /// reaches, and then raises the completion event of the state that became
    /// active. Its completion transition goes on in the same way. The function
    /// follows each of these ways over the targets of the description without
    /// regard to the conditions of the rules, so it can refuse a description that
    /// never reaches an exit point at run time.
    ///
    /// The history of a composite state can restore any of the states inside it,
    /// so the function takes each of these states as entered.
    fn reaches_exit_point<'a>(&'a self, mut pending: Vec<&'a Target>) -> bool {
        let mut visited: Vec<Name> = Vec::new();

        while let Some(target) = pending.pop() {
            let entered: Vec<&Vertex> = match target.destination {
                Destination::Exit(_) => return true,
                Destination::Terminate => continue,
                Destination::Vertex(name) => vec![self.vertex(name)],
                Destination::History(name) => {
                    pending.extend(
                        self.vertex(name)
                            .history
                            .iter()
                            .filter_map(|history| history.default.as_ref()),
                    );

                    self.vertices
                        .iter()
                        .filter(|inside| {
                            self.properly_contains(name, inside.name)
                                && !matches!(
                                    inside.kind,
                                    VertexKind::Composite | VertexKind::Choice
                                )
                        })
                        .collect()
                }
            };

            for vertex in entered {
                if visited.contains(&vertex.name) {
                    continue;
                }

                visited.push(vertex.name);

                // The state that raises the completion event: the state itself,
                // or the composite state around a final state.
                let completing = match (vertex.kind, vertex.parent) {
                    (VertexKind::Final, Some(parent)) => Some(self.vertex(parent)),
                    (VertexKind::Simple | VertexKind::Submachine, _) => Some(vertex),
                    (VertexKind::Final | VertexKind::Composite | VertexKind::Choice, _) => None,
                };

                pending.extend(vertex.initial.iter());
                pending.extend(vertex.branches.iter().map(|branch| &branch.target));
                pending.extend(completing.into_iter().flat_map(Vertex::completion_targets));
            }
        }

        false
    }

    /// Returns every target that the description names, apart from the targets
    /// of its entry points: the initial target, the recovery target and the
    /// targets of the vertices.
    fn targets(&self) -> impl Iterator<Item = &Target> {
        let selected = self.vertices.iter().flat_map(|vertex| {
            let answers = vertex
                .handler
                .iter()
                .filter_map(|rule| match &rule.answer {
                    Answer::Transition(target) | Answer::LocalTransition(target) => Some(target),
                    Answer::Unhandled | Answer::Handled | Answer::Defer => None,
                })
                .chain(vertex.replies.iter().map(|reply| &reply.target));

            vertex
                .branches
                .iter()
                .map(|branch| &branch.target)
                .chain(answers)
                .chain(vertex.completion_targets())
        });

        self.unselected_targets().chain(selected)
    }

    /// Checks that a choice has the function of a choice only, that the
    /// function always returns a target, and that every target is consistent.
    fn check_choice(&self, vertex: &Vertex) -> Result<(), Inconsistency> {
        let name = vertex.name;
        let has_other_behavior = vertex.entry
            || vertex.exit
            || vertex.data
            || vertex.initial.is_some()
            || vertex.completion.is_some()
            || !vertex.handler.is_empty();

        if has_other_behavior {
            return Err(Inconsistency::ChoiceWithBehavior(name));
        }

        let Some(last) = vertex.branches.last() else {
            return Err(Inconsistency::ChoiceWithoutBranches(name));
        };

        if !last.is_default() {
            return Err(Inconsistency::ChoiceWithoutDefault(name));
        }

        for branch in &vertex.branches {
            self.check_target(name, &branch.target)?;
        }

        Ok(())
    }

    /// Checks one rule of the handler or of the completion function of
    /// `vertex`. A completion function answers only `Unhandled` and
    /// `Transition`.
    fn check_rule(
        &self,
        vertex: &Vertex,
        rule: &Rule,
        is_handler: bool,
    ) -> Result<(), Inconsistency> {
        let name = vertex.name;

        if rule.bump != 0 && (!vertex.data || rule.answer == Answer::Unhandled) {
            return Err(Inconsistency::BumpWithoutEffect(name));
        }

        match rule.answer {
            Answer::Unhandled => {}
            Answer::Handled | Answer::Defer | Answer::LocalTransition(_) if !is_handler => {
                return Err(Inconsistency::IllFormedCompletion(name));
            }
            Answer::Handled | Answer::Defer => {}
            Answer::Transition(target) => self.check_target(name, &target)?,
            Answer::LocalTransition(target) => {
                self.check_target(name, &target)?;

                // The history of the answering composite state lies in its
                // region, so a local transition to it stays inside.
                let properly_inside = match target.destination {
                    Destination::Vertex(inside) => self.properly_contains(name, inside),
                    Destination::History(inside) => {
                        name == inside || self.properly_contains(name, inside)
                    }
                    Destination::Exit(_) | Destination::Terminate => false,
                };

                if vertex.kind != VertexKind::Composite || !properly_inside {
                    return Err(Inconsistency::IllFormedLocalTransition(name));
                }
            }
        }

        Ok(())
    }

    /// Checks that the target names a vertex that exists and that it carries
    /// data exactly if the vertex holds data.
    fn check_target(&self, user: Name, target: &Target) -> Result<(), Inconsistency> {
        match target.destination {
            Destination::Vertex(name) => {
                let Some(found) = self.find(name) else {
                    return Err(Inconsistency::UnknownVertex { user, name });
                };

                if found.data != target.data.is_some() {
                    return Err(Inconsistency::TargetData {
                        user,
                        vertex: name,
                        expected: found.data,
                    });
                }

                match (target.entry_point, &found.child) {
                    (None, _) => {}
                    (Some(entry_point), Some(child)) => {
                        if child.description.entry_point(entry_point).is_none() {
                            return Err(Inconsistency::UnknownEntryPoint {
                                user,
                                state: name,
                                entry_point,
                            });
                        }
                    }
                    (Some(_), None) => {
                        return Err(Inconsistency::EntryPointOutsideSubmachine {
                            user,
                            vertex: name,
                        });
                    }
                }
            }
            Destination::History(name) => {
                let Some(found) = self.find(name) else {
                    return Err(Inconsistency::UnknownVertex { user, name });
                };

                if found.kind != VertexKind::Composite || found.history.is_none() {
                    return Err(Inconsistency::HistoryTargetWithoutHistory {
                        user,
                        composite: name,
                    });
                }

                if target.data.is_some() {
                    return Err(Inconsistency::TargetData {
                        user,
                        vertex: "a history",
                        expected: false,
                    });
                }

                if target.entry_point.is_some() {
                    return Err(Inconsistency::EntryPointOutsideSubmachine {
                        user,
                        vertex: "a history",
                    });
                }
            }
            Destination::Exit(_) | Destination::Terminate => {
                if target.data.is_some() {
                    return Err(Inconsistency::TargetData {
                        user,
                        vertex: "a pseudostate",
                        expected: false,
                    });
                }

                if target.entry_point.is_some() {
                    return Err(Inconsistency::EntryPointOutsideSubmachine {
                        user,
                        vertex: "a pseudostate",
                    });
                }
            }
        }

        Ok(())
    }
}
