# Metaclass Constraints

This file holds the UML well-formedness constraints and operations of the state machine metaclasses. Each requirement ends with its source in OMG UML 2.5.1.

### ConnectionPointReference exit kinds

uml[sm.meta.reference-exit-point-kind]
Constraint `exit_pseudostates`: every Pseudostate in the `exit` end of a `ConnectionPointReference` must have kind `exitPoint`.
Source: OMG UML 2.5.1, 14.5.1.6, p. 346.

### ConnectionPointReference entry kinds

uml[sm.meta.reference-entry-point-kind]
Constraint `entry_pseudostates`: every Pseudostate in the `entry` end of a `ConnectionPointReference` must have kind `entryPoint`.
Source: OMG UML 2.5.1, 14.5.1.6, p. 346.

### FinalState has no exit Behavior

uml[sm.meta.final-state-no-exit-behavior]
Constraint `no_exit_behavior`: the `exit` end of a FinalState must be empty.
Source: OMG UML 2.5.1, 14.5.2.5, p. 346.

### FinalState has no outgoing Transitions

uml[sm.meta.final-state-no-outgoing]
Constraint `no_outgoing_transitions`: a FinalState must have no outgoing Transitions, so the number of Transitions in `outgoing` is zero.
Source: OMG UML 2.5.1, 14.5.2.5, p. 346.

### FinalState has no Regions

uml[sm.meta.final-state-no-regions]
Constraint `no_regions`: a FinalState must own no Regions.
Source: OMG UML 2.5.1, 14.5.2.5, p. 346.

### FinalState does not reference a submachine

uml[sm.meta.final-state-no-submachine]
Constraint `cannot_reference_submachine`: the `submachine` end of a FinalState must be empty.
Source: OMG UML 2.5.1, 14.5.2.5, p. 347.

### FinalState has no entry Behavior

uml[sm.meta.final-state-no-entry-behavior]
Constraint `no_entry_behavior`: the `entry` end of a FinalState must be empty.
Source: OMG UML 2.5.1, 14.5.2.5, p. 347.

### History vertices have at most one outgoing Transition

uml[sm.meta.history-single-outgoing]
Constraint `history_vertices`: a Pseudostate of kind `deepHistory` or `shallowHistory` can have at most one outgoing Transition.
Source: OMG UML 2.5.1, 14.5.6.7, p. 351.

### Region has at most one deep history Vertex

uml[sm.meta.region-single-deep-history]
Constraint `deep_history_vertex`: a Region owns at most one Pseudostate of kind `deepHistory` among its subvertices.
Source: OMG UML 2.5.1, 14.5.8.6, p. 354.

### Region has at most one shallow history Vertex

uml[sm.meta.region-single-shallow-history]
Constraint `shallow_history_vertex`: a Region owns at most one Pseudostate of kind `shallowHistory` among its subvertices.
Source: OMG UML 2.5.1, 14.5.8.6, p. 354.

### Connection point references belong to submachine States

uml[sm.meta.submachine-connection-references]
The prose of the State description says only submachine States can have connection point references, so a State that is not a submachine State has no ConnectionPointReference in `connection`. The constraint `submachine_states` is written in OCL as the converse: when a State is a submachine State, its `connection` end is non-empty. Both statements apply, so a submachine State has at least one ConnectionPointReference and every other State has none. Rule `sm.sub.connection-point-reference` describes these elements.
Source: OMG UML 2.5.1, 14.5.9.8, p. 356.

### Submachine connection points match the submachine definition

uml[sm.meta.submachine-connection-matching]
Constraint `destinations_or_sources_of_transitions`: for a submachine State, every ConnectionPointReference in `connection` must have its `entry` and `exit` Pseudostates defined in the submachine StateMachine (each such Pseudostate has `stateMachine` equal to the State's `submachine`). The connection point references used as Transition targets or sources must therefore be defined as entry or exit points of the submachine. Rule `sm.sub.connection-point-matching` states the same matching in prose.
Source: OMG UML 2.5.1, 14.5.9.8, p. 357.

### Submachine States have no Regions

uml[sm.meta.submachine-no-regions]
Constraint `submachine_or_regions`: a State cannot have both a submachine and Regions. Being composite excludes being a submachine State.
Source: OMG UML 2.5.1, 14.5.9.8, p. 357.

### StateMachine LCA operation

uml[sm.meta.least-common-ancestor-region]
The operation `LCA(s1, s2)` returns the Region that is the least common ancestor of Vertices `s1` and `s2` in the StateMachine containment hierarchy. If `s2` is an ancestor of `s1`, the result is the container Region of `s2`. Otherwise, if `s1` is an ancestor of `s2`, the result is the container Region of `s1`. Otherwise the result is `LCA` applied to the States that contain the two Vertices' container Regions.
Source: OMG UML 2.5.1, 14.5.10.6, p. 358.

### StateMachine ancestor operation

uml[sm.meta.ancestor-operation]
The query `ancestor(s1, s2)` is documented as checking whether Vertex `s2` is an ancestor of Vertex `s1`. Its body returns true when `s2` equals `s1`. Otherwise, when the Region containing `s1` is owned by a StateMachine, the body returns true. Otherwise, when the Region containing `s2` is owned by a StateMachine, it returns false. Otherwise it recurses with `s1` and the State that contains `s2`.
Variation point: the body and the documented purpose disagree. Read literally, the second branch returns true for any `s2` whenever `s1` is at top level, even when `s2` does not enclose `s1`. An implementation may follow either reading. This library follows the documented meaning, in which `s2` encloses `s1`.
Source: OMG UML 2.5.1, 14.5.10.6, p. 358.

### StateMachine LCAState operation

uml[sm.meta.least-common-ancestor-state]
The operation `LCAState(v1, v2)` returns the nearest composite State that contains both input Vertices. If `v2` is a State and `v2` is an ancestor of `v1`, the result is `v2`. Otherwise, if `v1` is a State and `v1` is an ancestor of `v2`, the result is `v1`. Otherwise, if either Vertex has no containing State, the result is null. Otherwise the result is `LCAState` applied to the States that contain the two Vertices.
Source: OMG UML 2.5.1, 14.5.10.6, p. 359.

### StateMachine connection points are entry or exit kinds

uml[sm.meta.machine-connection-point-kinds]
Constraint `connection_points`: every Pseudostate in `connectionPoint` must have kind `entryPoint` or `exitPoint`.
Source: OMG UML 2.5.1, 14.5.10.7, p. 359.

### Internal Transitions are self-loops on a State

uml[sm.meta.internal-self-loop]
Constraint `state_is_internal`: when the kind is `internal`, the source must be a State and the source and target must be the same Vertex.
Source: OMG UML 2.5.1, 14.5.11.8, p. 361.

### Pseudostate outgoing Transitions have no trigger except from initial

uml[sm.meta.pseudostate-no-trigger]
Constraint `outgoing_pseudostates`: when the source of a Transition is a Pseudostate whose kind is not `initial`, the Transition has no trigger.
Source: OMG UML 2.5.1, 14.5.11.8, p. 361.

### Local Transitions start at a composite State or entry point

uml[sm.meta.local-source-kinds]
Constraint `state_is_local`: when the kind is `local`, the source must be a composite State or a Pseudostate of kind `entryPoint`.
Removed from the UML text: an entry point on a composite State as the source of a local Transition. Entry points on composite States are not implemented.
Source: OMG UML 2.5.1, 14.5.11.8, p. 361.

### Transition Vertices belong to the Transition's StateMachine

uml[sm.meta.transition-vertex-containment]
Constraint `transition_vertices`: the source and target Vertices of a Transition must be contained in the same StateMachine as the Transition. Both must return the same `containingStateMachine()` as the Transition.
Source: OMG UML 2.5.1, 14.5.11.8, p. 362.

### TransitionKind internal literal

uml[sm.meta.internal-kind-literal]
`TransitionKind` is an Enumeration used to distinguish the kinds of Transition. The literal `internal` means that the Transition, when triggered, occurs without exiting or entering the source State and therefore causes no state change. The entry and exit conditions of the source State are not invoked. An internal Transition can be taken even when the StateMachine is in one or more Regions nested within the associated State.
Source: OMG UML 2.5.1, 14.5.12.1, 14.5.12.3, p. 362.

### TransitionKind local literal

uml[sm.meta.local-kind-literal]
The literal `local` means that the Transition, when triggered, does not exit the composite source State. It does exit and re-enter any State within the composite State that is in the current State configuration.
Source: OMG UML 2.5.1, 14.5.12.3, p. 362.
