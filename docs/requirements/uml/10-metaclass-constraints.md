# Metaclass Constraints

This file holds the UML well-formedness constraints and operations of the state machine metaclasses. Each requirement ends with its source in OMG UML 2.5.1.

### SM-META-006 ConnectionPointReference exit kinds

uml[sm.meta.006]
Constraint `exit_pseudostates`: every Pseudostate in the `exit` end of a `ConnectionPointReference` must have kind `exitPoint`.
Source: OMG UML 2.5.1, 14.5.1.6, p. 346. Rulebook: SM-META-006.

### SM-META-007 ConnectionPointReference entry kinds

uml[sm.meta.007]
Constraint `entry_pseudostates`: every Pseudostate in the `entry` end of a `ConnectionPointReference` must have kind `entryPoint`.
Source: OMG UML 2.5.1, 14.5.1.6, p. 346. Rulebook: SM-META-007.

### SM-META-010 FinalState has no exit Behavior

uml[sm.meta.010]
Constraint `no_exit_behavior`: the `exit` end of a FinalState must be empty.
Source: OMG UML 2.5.1, 14.5.2.5, p. 346. Rulebook: SM-META-010.

### SM-META-011 FinalState has no outgoing Transitions

uml[sm.meta.011]
Constraint `no_outgoing_transitions`: a FinalState must have no outgoing Transitions, so the number of Transitions in `outgoing` is zero.
Source: OMG UML 2.5.1, 14.5.2.5, p. 346. Rulebook: SM-META-011.

### SM-META-012 FinalState has no Regions

uml[sm.meta.012]
Constraint `no_regions`: a FinalState must own no Regions.
Source: OMG UML 2.5.1, 14.5.2.5, p. 346. Rulebook: SM-META-012.

### SM-META-013 FinalState does not reference a submachine

uml[sm.meta.013]
Constraint `cannot_reference_submachine`: the `submachine` end of a FinalState must be empty.
Source: OMG UML 2.5.1, 14.5.2.5, p. 347. Rulebook: SM-META-013.

### SM-META-014 FinalState has no entry Behavior

uml[sm.meta.014]
Constraint `no_entry_behavior`: the `entry` end of a FinalState must be empty.
Source: OMG UML 2.5.1, 14.5.2.5, p. 347. Rulebook: SM-META-014.

### SM-META-042 History vertices have at most one outgoing Transition

uml[sm.meta.042]
Constraint `history_vertices`: a Pseudostate of kind `deepHistory` or `shallowHistory` can have at most one outgoing Transition.
Source: OMG UML 2.5.1, 14.5.6.7, p. 351. Rulebook: SM-META-042.

### SM-META-057 Region has at most one deep history Vertex

uml[sm.meta.057]
Constraint `deep_history_vertex`: a Region owns at most one Pseudostate of kind `deepHistory` among its subvertices.
Source: OMG UML 2.5.1, 14.5.8.6, p. 354. Rulebook: SM-META-057.

### SM-META-058 Region has at most one shallow history Vertex

uml[sm.meta.058]
Constraint `shallow_history_vertex`: a Region owns at most one Pseudostate of kind `shallowHistory` among its subvertices.
Source: OMG UML 2.5.1, 14.5.8.6, p. 354. Rulebook: SM-META-058.

### SM-META-076 Connection point references belong to submachine States

uml[sm.meta.076]
The prose of the State description says only submachine States can have connection point references, so a State that is not a submachine State has no ConnectionPointReference in `connection`. The constraint `submachine_states` is written in OCL as the converse: when a State is a submachine State, its `connection` end is non-empty. Both statements apply, so a submachine State has at least one ConnectionPointReference and every other State has none.
Source: OMG UML 2.5.1, 14.5.9.8, p. 356. Rulebook: SM-META-076.

### SM-META-077 Submachine connection points match the submachine definition

uml[sm.meta.077]
Constraint `destinations_or_sources_of_transitions`: for a submachine State, every ConnectionPointReference in `connection` must have its `entry` and `exit` Pseudostates defined in the submachine StateMachine (each such Pseudostate has `stateMachine` equal to the State's `submachine`). The connection point references used as Transition targets or sources must therefore be defined as entry or exit points of the submachine.
Source: OMG UML 2.5.1, 14.5.9.8, p. 357. Rulebook: SM-META-077.

### SM-META-079 Submachine States have no Regions

uml[sm.meta.079]
Constraint `submachine_or_regions`: a State cannot have both a submachine and Regions. Being composite excludes being a submachine State.
Source: OMG UML 2.5.1, 14.5.9.8, p. 357. Rulebook: SM-META-079.

### SM-META-085 StateMachine LCA operation

uml[sm.meta.085]
The operation `LCA(s1, s2)` returns the Region that is the least common ancestor of Vertices `s1` and `s2` in the StateMachine containment hierarchy. If `s2` is an ancestor of `s1`, the result is the container Region of `s2`. Otherwise, if `s1` is an ancestor of `s2`, the result is the container Region of `s1`. Otherwise the result is `LCA` applied to the States that contain the two Vertices' container Regions.
Source: OMG UML 2.5.1, 14.5.10.6, p. 358. Rulebook: SM-META-085.

### SM-META-086 StateMachine ancestor operation

uml[sm.meta.086]
The query `ancestor(s1, s2)` is documented as checking whether Vertex `s2` is an ancestor of Vertex `s1`. Its body returns true when `s2` equals `s1`. Otherwise, when the Region containing `s1` is owned by a StateMachine, the body returns true. Otherwise, when the Region containing `s2` is owned by a StateMachine, it returns false. Otherwise it recurses with `s1` and the State that contains `s2`.
Variation point: the body and the documented purpose disagree. Read literally, the second branch returns true for any `s2` whenever `s1` is at top level, even when `s2` does not enclose `s1`. An implementation may follow either reading. This library follows the documented meaning, in which `s2` encloses `s1`.
Source: OMG UML 2.5.1, 14.5.10.6, p. 358. Rulebook: SM-META-086.

### SM-META-089 StateMachine LCAState operation

uml[sm.meta.089]
The operation `LCAState(v1, v2)` returns the nearest composite State that contains both input Vertices. If `v2` is a State and `v2` is an ancestor of `v1`, the result is `v2`. Otherwise, if `v1` is a State and `v1` is an ancestor of `v2`, the result is `v1`. Otherwise, if either Vertex has no containing State, the result is null. Otherwise the result is `LCAState` applied to the States that contain the two Vertices.
Source: OMG UML 2.5.1, 14.5.10.6, p. 359. Rulebook: SM-META-089.

### SM-META-090 StateMachine connection points are entry or exit kinds

uml[sm.meta.090]
Constraint `connection_points`: every Pseudostate in `connectionPoint` must have kind `entryPoint` or `exitPoint`.
Source: OMG UML 2.5.1, 14.5.10.7, p. 359. Rulebook: SM-META-090.

### SM-META-108 Internal Transitions are self-loops on a State

uml[sm.meta.108]
Constraint `state_is_internal`: when the kind is `internal`, the source must be a State and the source and target must be the same Vertex.
Source: OMG UML 2.5.1, 14.5.11.8, p. 361. Rulebook: SM-META-108.

### SM-META-109 Pseudostate outgoing Transitions have no trigger except from initial

uml[sm.meta.109]
Constraint `outgoing_pseudostates`: when the source of a Transition is a Pseudostate whose kind is not `initial`, the Transition has no trigger.
Source: OMG UML 2.5.1, 14.5.11.8, p. 361. Rulebook: SM-META-109.

### SM-META-112 Local Transitions start at a composite State or entry point

uml[sm.meta.112]
Constraint `state_is_local`: when the kind is `local`, the source must be a composite State or a Pseudostate of kind `entryPoint`.
Removed from the UML text: an entry point on a composite State as the source of a local Transition. Entry points on composite States are not implemented.
Source: OMG UML 2.5.1, 14.5.11.8, p. 361. Rulebook: SM-META-112.

### SM-META-115 Transition Vertices belong to the Transition's StateMachine

uml[sm.meta.115]
Constraint `transition_vertices`: the source and target Vertices of a Transition must be contained in the same StateMachine as the Transition. Both must return the same `containingStateMachine()` as the Transition.
Source: OMG UML 2.5.1, 14.5.11.8, p. 362. Rulebook: SM-META-115.

### SM-META-116 TransitionKind internal literal

uml[sm.meta.116]
`TransitionKind` is an Enumeration used to distinguish the kinds of Transition. The literal `internal` means that the Transition, when triggered, occurs without exiting or entering the source State and therefore causes no state change. The entry and exit conditions of the source State are not invoked. An internal Transition can be taken even when the StateMachine is in one or more Regions nested within the associated State.
Source: OMG UML 2.5.1, 14.5.12.1, 14.5.12.3, p. 362. Rulebook: SM-META-116.

### SM-META-117 TransitionKind local literal

uml[sm.meta.117]
The literal `local` means that the Transition, when triggered, does not exit the composite source State. It does exit and re-enter any State within the composite State that is in the current State configuration.
Source: OMG UML 2.5.1, 14.5.12.3, p. 362. Rulebook: SM-META-117.
