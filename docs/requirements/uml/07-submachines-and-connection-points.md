# Submachines and Connection Points

This file holds the UML rules about submachine `State` elements, `ConnectionPointReference` bindings and the `entryPoint` and `exitPoint` kinds of `Pseudostate`. Each requirement ends with its source in OMG UML 2.5.1.

### Submachine State references a StateMachine

uml[sm.sub.submachine-reference]
A submachine State is a State whose `isSubmachineState` attribute is true. It represents a reference to a corresponding submachine `StateMachine`, which is a distinct Behavior specification that may be defined in a different context from the one where the submachine State is used (invoked). Because of this separation, the submachine State requires the more complex binding described in `sm.sub.connection-point-reference` and `sm.sub.connection-point-matching`.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311.

### Submachine State is a macro-like insertion

uml[sm.sub.macro-like-insertion]
A submachine State implies a macro-like insertion of the specification of its submachine `StateMachine`. It is semantically equivalent to a composite State. The Regions of the submachine `StateMachine` are the Regions of the composite State. The entry, exit and effect Behaviors and the internal Transitions are those defined as contained in the submachine State.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311.

### Each submachine State is a distinct instantiation

uml[sm.sub.distinct-instantiation]
Each submachine State represents a distinct instantiation of a submachine. This holds even when two or more submachine States reference the same submachine `StateMachine`.
Source: OMG UML 2.5.1, 14.2.3.4.7 (NOTE), p. 311.

### Entering a submachine through its initial Pseudostate

uml[sm.sub.entry-via-initial]
A submachine `StateMachine` may be entered through its default (initial) Pseudostate or through any of its entry points. Entering through the initial Pseudostate has the same meaning as for ordinary composite States.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311.

### Entering a submachine through an entry point

uml[sm.sub.entry-via-entry-point]
Entering a submachine `StateMachine` through an entry point implies that the entry Behavior of the submachine State is executed, followed by the Transition from the entry point to the target Vertex within the submachine State. An entry point is equivalent to a junction Pseudostate. Any guards associated with these entry point Transitions must evaluate to true for the specification to be well formed.
Removed from the UML text: the fork Pseudostate that stands for an entry point of an orthogonal composite State. The fork Pseudostate and the orthogonal Regions are not implemented.
Replaced in the UML text: the composite State by the submachine State, which is the State that owns the entered submachine.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311.

### Exiting a submachine

uml[sm.sub.submachine-exit]
A submachine `StateMachine` can be exited as a result of one of three events: reaching its `FinalState`, triggering of a group Transition originating from the submachine State, or taking an exit point. Exiting through a `FinalState` or through a group Transition has the same meaning as for ordinary composite States. Exiting through an exit point is defined by `sm.sub.entry-reference-target` and `sm.entry.entry-point-default-entry`.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311 to 312.

### ConnectionPointReference binds the submachine State boundary

uml[sm.sub.connection-point-reference]
A `ConnectionPointReference` represents a point on a submachine State at which a Transition either terminates or originates. A `ConnectionPointReference` is therefore a usage, as part of a submachine State, of an entry or exit point defined in the `StateMachine` that the submachine State references. `ConnectionPointReference` elements of a submachine State can be used as sources or targets of Transitions. As targets of incoming Transitions they represent entries into the submachine `StateMachine`, and as sources of outgoing Transitions they represent exits out of it. Rule `sm.meta.submachine-connection-references` states the constraint on these elements.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311; 14.2.3.5, p. 312.

### Each ConnectionPointReference matches a point in the submachine

uml[sm.sub.connection-point-matching]
Each `ConnectionPointReference` of a submachine State must be matched by a corresponding entry point or exit point in the referenced submachine `StateMachine`. This matching is the binding mechanism between a submachine invocation and its specification. Rule `sm.meta.submachine-connection-matching` states the constraint in OCL.
Source: OMG UML 2.5.1, 14.2.3.4.7, p. 311.

### Entry point ConnectionPointReference as Transition target

uml[sm.sub.entry-reference-target]
When an entry point `ConnectionPointReference` is the target of a Transition, the target of that Transition is the `entryPoint` Pseudostate defined in the submachine of the submachine State. As a result, the Regions of the submachine `StateMachine` are entered through the corresponding `entryPoint` Pseudostates.
Source: OMG UML 2.5.1, 14.2.3.5, p. 312.

### Exit point ConnectionPointReference as Transition source

uml[sm.sub.exit-reference-source]
When an exit point `ConnectionPointReference` is the source of a Transition, the source of that Transition is the `exitPoint` Pseudostate defined in the submachine of the submachine State that has the exit point connection point. When a Region of the submachine `StateMachine` reaches the corresponding exit point, the submachine State is exited through this exit point.
Source: OMG UML 2.5.1, 14.2.3.5, p. 312.

### entryPoint Pseudostate kind

uml[sm.sub.entry-point-kind]
A `Pseudostate` whose kind is `entryPoint` represents an entry point of a `StateMachine` that encapsulates the internals of that `StateMachine`. In each Region of the owning `StateMachine`, there must be at most a single Transition from the entry point to a Vertex within that Region.
Removed from the UML text: the composite State as the owner of an entry point. Entry points on composite States are not implemented.
Source: OMG UML 2.5.1, 14.2.3.7 (kind `entryPoint`), p. 313.

### entryPoint Pseudostate with multiple Regions

uml[sm.sub.entry-point-regions]
When the owning State has an associated entry Behavior, that entry Behavior is executed before any Behavior associated with the outgoing Transition of the entry point.
Removed from the UML text: the sentence about multiple Regions and the fork Pseudostate. The orthogonal Regions and the fork Pseudostate are not implemented.
Source: OMG UML 2.5.1, 14.2.3.7 (kind `entryPoint`, NOTE), p. 313.

### exitPoint Pseudostate kind

uml[sm.sub.exit-point-kind]
A `Pseudostate` whose kind is `exitPoint` represents an exit point of a `StateMachine` that encapsulates the internals of that `StateMachine`. A Transition terminating on an exit point within any Region of a `StateMachine` referenced by a submachine State implies exiting that submachine State, with execution of its associated exit Behavior.
Removed from the UML text: the composite State as the owner of an exit point. Exit points on composite States are not implemented.
Source: OMG UML 2.5.1, 14.2.3.7 (kind `exitPoint`), p. 313.

### Exit point is the inverse of entry point

uml[sm.sub.exit-point-inverse]
Exit points are the inverse of entry points. Transitions originating from a Vertex within the submachine State can terminate on the exit point. In a well-formed model, such a Transition must be paired with a corresponding external Transition outgoing from the same exit point, which represents the continuation of the terminating Transition.
Removed from the UML text: the composite State as the owner of entry points and exit points. Entry points and exit points on composite States are not implemented, so the requirement applies to submachine States.
Source: OMG UML 2.5.1, 14.2.3.4 (unnumbered subsection "Encapsulated composite States"), p. 311.
