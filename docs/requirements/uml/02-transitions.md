# Transitions

This file holds the UML rules about `Transition`: its kinds, group transitions, completion transitions, guards and compound transitions. Each requirement ends with its source in OMG UML 2.5.1.

### Transition as a directed arc

uml[sm.trans.transition-directed-arc]
A `Transition` is a single directed arc that originates from exactly one source `Vertex` and terminates on exactly one target `Vertex`. The source and target may be the same `Vertex`. A `Transition` specifies a valid fragment of a `StateMachine` `Behavior`. It may have an associated effect `Behavior`, which is executed when the `Transition` is traversed.
Source: OMG UML 2.5.1, 14.2.3.8, p. 314.

### Duration of traversal

uml[sm.trans.traversal-duration]
The duration of a `Transition` traversal is not defined by the specification. A traversal may be treated as taking zero time or non-zero time.
Variation point: a traversal may be modeled as instantaneous (zero time) or as taking time (non-zero time). The choice is left to the semantic interpretation of the implementation.
Source: OMG UML 2.5.1, 14.2.3.8 (NOTE), p. 314.

### Transitions execute inside compound transitions

uml[sm.trans.inside-compound-transition]
A `Transition` is always executed as part of a compound transition. A compound transition takes a `StateMachine` execution from one stable state configuration to another. The structure and ordering of compound transitions are described in 14.2.3.8.4 (`sm.trans.compound-transition-trace`, `sm.trans.compound-transition-roots`, `sm.trans.initial-transition-root`, `sm.trans.behavior-partial-order`, `sm.trans.effect-before-composite-entry` and `sm.trans.no-true-guard-at-choice`).
Removed from the UML text: the references to the rules about branching in compound transitions, about the concurrency of fork branches and about the selection among true guards at choice or join points, which are not requirements, and the words "of this file".
Source: OMG UML 2.5.1, 14.2.3.8, p. 314.

### Triggers of a Transition

uml[sm.trans.transition-triggers]
A `Transition` may own a set of `Trigger`s. Each `Trigger` specifies an `Event` whose occurrence, when dispatched, may trigger traversal of the `Transition`. A `Trigger` is enabled when the dispatched `Event` occurrence matches its `Event` type.
Source: OMG UML 2.5.1, 14.2.3.8, p. 314.

### Kind attribute of a Transition

uml[sm.trans.kind-attribute]
The `kind` attribute of a `Transition` determines its semantics relative to its source Vertex. The attribute takes one of three values: `external`, `local` or `internal`.
Source: OMG UML 2.5.1, 14.2.3.8.1, p. 314.

### External kind

uml[sm.trans.external-kind]
A `Transition` of kind `external` exits its source Vertex. If the source Vertex is a State, executing the `Transition` executes the exit `Behavior` of that State.
Source: OMG UML 2.5.1, 14.2.3.8.1, p. 314.

### Local kind

uml[sm.trans.local-kind]
A `Transition` of kind `local` does not exit its containing State, so the exit `Behavior` of the containing State is not executed. The target Vertex of a local `Transition` must differ from its source Vertex. A local `Transition` can only exist within a composite State.
Source: OMG UML 2.5.1, 14.2.3.8.1, p. 314.

### Internal kind

uml[sm.trans.internal-kind]
A `Transition` of kind `internal` is a self-transition whose source and target are the same State. The State is never exited and therefore never re-entered, so no exit `Behavior` and no entry `Behavior` is executed when the `Transition` is traversed. An internal `Transition` can only be defined when its source Vertex is a State. The specification describes `internal` as a special case of `local`.
Source: OMG UML 2.5.1, 14.2.3.8.1, p. 314.

### External group Transition

uml[sm.trans.external-group-transition]
An external group `Transition` exits all substates of the composite State. The exit `Behavior`s are executed starting with the innermost States in the active state configuration.
Source: OMG UML 2.5.1, 14.2.3.8.2, p. 314.

### Local group Transition

uml[sm.trans.local-group-transition]
For a local group `Transition`, the exit `Behavior` of the source State and the entry `Behavior` of the target State are executed. The exit and entry `Behavior`s of the containing State are not executed.
Source: OMG UML 2.5.1, 14.2.3.8.2, p. 314.

### Completion Transition

uml[sm.trans.completion-transition]
A completion `Transition` is a special kind of `Transition` with an implicit trigger. The `Event` that enables this trigger is called a completion event. A completion event signifies that all `Behavior`s associated with the source State of the completion `Transition` have completed execution.
Source: OMG UML 2.5.1, 14.2.3.8.3, p. 314.

### Completion event of a simple State

uml[sm.trans.completion-simple-state]
For a simple State, a completion event is generated when the entry `Behavior` of that State has completed execution. If the entry `Behavior` is not defined for the State, the completion event is generated upon entry into the State.
Removed from the UML text: the doActivity `Behavior` of the State. The doActivity Behaviors are not implemented.
Source: OMG UML 2.5.1, 14.2.3.8.3, p. 314.

### Completion event of a composite State

uml[sm.trans.completion-composite-state]
For a composite State, a completion event is generated only when all internal activities of the State (for example its entry `Behavior`) have completed execution and its Region has reached a `FinalState`.
Removed from the UML text: the doActivity `Behavior` and the orthogonal Regions, so that the rule speaks of the single Region of the composite State. The doActivity Behaviors and the orthogonal Regions are not implemented.
Source: OMG UML 2.5.1, 14.2.3.8.3, pp. 314 to 315.

### Completion event of a submachine State

uml[sm.trans.completion-submachine-state]
For a submachine State, a completion event is generated only when all internal activities of the State have completed execution and the submachine `StateMachine` execution has reached a `FinalState`.
Source: OMG UML 2.5.1, 14.2.3.8.3, p. 315.

### Dispatch priority of completion events

uml[sm.trans.completion-dispatch-priority]
Completion events have dispatching priority. They are dispatched ahead of any pending `Event` occurrences in the event pool. Rule `sm.evt.completion-event-priority` states the same priority.
Source: OMG UML 2.5.1, 14.2.3.8.3, p. 315.

### Termination on completion of the top-level Regions

uml[sm.trans.termination-on-completion]
Completion of all top-level Regions in a `StateMachine` corresponds to completion of the `Behavior` of the `StateMachine`, and this results in its termination.
Source: OMG UML 2.5.1, 14.2.3.8.3, p. 315.

### Guard of a Transition

uml[sm.trans.transition-guard]
A `Transition` may have an associated guard `Constraint`. A `Transition` whose guard evaluates to false is disabled. A `Transition` without a guard is treated as if it had a guard that is always true.
Source: OMG UML 2.5.1, 14.2.3.8.3 (subsection "Transition guards"), p. 315.

### Guard evaluation time

uml[sm.trans.guard-evaluation-time]
Guards are evaluated before the compound transition that contains them is enabled. The exception is a guard on a `Transition` that originates from a choice `Pseudostate`: such a guard is evaluated when the choice point is reached.
Source: OMG UML 2.5.1, 14.2.3.8.3 (subsection "Transition guards"), p. 315.

### Guard on a completion Transition

uml[sm.trans.completion-transition-guard]
A completion `Transition` may also have a guard.
Source: OMG UML 2.5.1, 14.2.3.8.3 (subsection "Transition guards", NOTE), p. 315.

### Compound transition as a traversal trace

uml[sm.trans.compound-transition-trace]
When an `Event` occurrence triggers an enabled `Transition`, or when a `StateMachine` execution is created, the execution can traverse a set of connected and nested Transitions and Vertices until a stable state configuration is reached. A trace of this traversal is called a compound transition. In the general case, a compound transition can be represented by an acyclic directed graph.
Source: OMG UML 2.5.1, 14.2.3.8.4, p. 315.

### Roots of a compound transition

uml[sm.trans.compound-transition-roots]
The root (source) of the graph of a compound transition is one of two things: a `Transition` with one or more `Trigger`s defined; or a completion `Transition`.
Removed from the UML text: the set of Transitions from different orthogonal Regions that converge on a join `Pseudostate`. The orthogonal Regions and the join Pseudostate are not implemented.
Source: OMG UML 2.5.1, 14.2.3.8.4, p. 315.

### Initial Transition as root

uml[sm.trans.initial-transition-root]
A `Transition` originating from an initial `Pseudostate` of the topmost Region, that is a Region owned by the `StateMachine`, is also a root of a compound transition. This variant applies only when the `StateMachine` instance is created.
Source: OMG UML 2.5.1, 14.2.3.8.4, p. 315.

### Partial order of Behavior executions

uml[sm.trans.behavior-partial-order]
The overall behavior that results from executing a compound transition is a partially ordered set of executions of the `Behavior`s associated with the traversed elements (Vertices and Transitions). The partial order is determined by the order in which those elements are encountered during the traversal.
Source: OMG UML 2.5.1, 14.2.3.8.4, p. 315.

### Effect before entry into a composite State

uml[sm.trans.effect-before-composite-entry]
If a `Transition` entering a composite State terminates on a substate of that State, the effect `Behavior` of the `Transition` is executed before the entry `Behavior` of the composite State, and the entry `Behavior` of the substate follows.
Source: OMG UML 2.5.1, 14.2.3.8.4, p. 315.

### No true guard at a choice Pseudostate

uml[sm.trans.no-true-guard-at-choice]
If no guard of the outgoing Transitions originating from a choice `Pseudostate` evaluates to true when the `Pseudostate` is reached, the model is ill formed. Rule `sm.pseudo.choice-without-true-guard` states the same condition for the choice `Pseudostate`.
Source: OMG UML 2.5.1, 14.2.3.8.4, p. 315.

### Source and target sets of local Transitions

uml[sm.trans.local-transition-endpoints]
A `Transition` of kind local can originate from the border of the containing composite State or from a Vertex within the composite State. A local `Transition` can terminate only on the border of the composite State or on a Vertex within the composite State.
Removed from the UML text: the entry points and the exit points of the composite State. Entry points and exit points on composite States are not implemented.
Source: OMG UML 2.5.1, 14.2.4.9, p. 334.

### Target set of external Transitions

uml[sm.trans.external-target-set]
A `Transition` of kind external can target any Vertex contained within or external to its source Vertex.
Source: OMG UML 2.5.1, 14.2.4.9, p. 334.

### Target set of external self-transitions

uml[sm.trans.external-self-target-set]
In an external self `Transition` whose source is a State, or an exit point on a State, the target may be the State itself or an entry point on that State.
Removed from the UML text: an entry point on a composite State as the target of an external self Transition. Entry points on composite States are not implemented.
Source: OMG UML 2.5.1, 14.2.4.9, p. 334.
