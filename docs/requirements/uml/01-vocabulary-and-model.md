# Vocabulary and Model of StateMachines

This file holds the UML rules about the abstract syntax of state machines and the general semantics of `StateMachine`, `Region`, `Vertex` and `State`. Each requirement ends with its source in OMG UML 2.5.1.

### SM-CORE-004 StateMachine owns Regions

uml[sm.core.004]
In the abstract syntax, a `StateMachine` owns one or more `Region` elements through its region association, whose multiplicity is 1..*. Each such `Region` is a top-level Region of that `StateMachine`.
Source: OMG UML 2.5.1, 14.2.2, p. 306. Rulebook: SM-CORE-004.

### SM-CORE-016 Activation time of a Region

uml[sm.core.016]
A `Region` becomes active, meaning it begins executing, either when its owning `State` is entered or, if it is a top-level Region directly owned by a `StateMachine`, when that `StateMachine` starts executing.
Source: OMG UML 2.5.1, 14.2.3.2, p. 307. Rulebook: SM-CORE-016.

### SM-CORE-017 Default activation of a Region

uml[sm.core.017]
A default activation of a `Region` occurs when the Region is entered implicitly. This is the case when the Region is not entered through an incoming `Transition` that terminates on one of its component `Vertex` elements (for example a `State` or a history `Pseudostate`), but instead through a local or external `Transition` that terminates on the containing `State`, or, for a top-level Region, when the `StateMachine` starts executing. A default activation starts execution with the `Transition` that originates from the initial `Pseudostate` of the Region, if one is defined.
Source: OMG UML 2.5.1, 14.2.3.2, p. 307. Rulebook: SM-CORE-017.

### SM-CORE-018 Region without an initial Pseudostate

uml[sm.core.018]
If a `Region` has no initial `Pseudostate`, the specification does not define a single approach.
Variation point: when a `Region` without an initial `Pseudostate` is default-activated, an implementation may either deem the model ill defined, or leave the Region inactive while its containing `State` remains active, so that the containing composite State is treated as a simple (leaf) State.
Source: OMG UML 2.5.1, 14.2.3.2, p. 307. Rulebook: SM-CORE-018.

### SM-CORE-019 Explicit activation of a Region

uml[sm.core.019]
An explicit activation of a `Region` occurs when the Region is entered by a `Transition` that terminates on one of the `Vertex` elements contained in that Region.
Removed from the UML text: the sentences about orthogonal Regions and the fork `Pseudostate`. The orthogonal Regions are not implemented.
Source: OMG UML 2.5.1, 14.2.3.2, p. 307. Rulebook: SM-CORE-019.

### SM-CORE-021 Transitive Vertices

uml[sm.core.021]
In general, `Pseudostate` and `ConnectionPointReference` Vertices are transitive. A compound Transition execution passes through them, arriving on an incoming `Transition` and leaving on an outgoing `Transition` without pause. An execution does not come to rest in such a Vertex.
Source: OMG UML 2.5.1, 14.2.3.3, p. 307. Rulebook: SM-CORE-021.

### SM-CORE-022 Stable Vertices

uml[sm.core.022]
`State` and `FinalState` are stable Vertices. When a `StateMachine` execution enters one of them, it remains in that Vertex until either an `Event` occurs that triggers a `Transition` moving the execution to a different `State`, or the `StateMachine` is terminated.
Source: OMG UML 2.5.1, 14.2.3.3, p. 307. Rulebook: SM-CORE-022.

### SM-CORE-024 Kinds of State

uml[sm.core.024]
Three kinds of `State` are distinguished: simple State (`isSimple` = true), composite State (`isComposite` = true), and submachine State (`isSubmachineState` = true).
Source: OMG UML 2.5.1, 14.2.3.4.1, p. 308. Rulebook: SM-CORE-024.

### SM-CORE-025 Simple State

uml[sm.core.025]
A simple `State` has no internal `Vertex` elements and no internal `Transition` elements.
Source: OMG UML 2.5.1, 14.2.3.4.1, p. 308. Rulebook: SM-CORE-025.

### SM-CORE-026 Composite State

uml[sm.core.026]
A composite `State` contains exactly one `Region`. A `State` whose `isComposite` attribute is true is therefore one that owns a `Region`.
Removed from the UML text: the orthogonal State with multiple Regions (`isOrthogonal` = true). The orthogonal Regions are not implemented.
Source: OMG UML 2.5.1, 14.2.3.4.1, p. 308; 14.2.2, p. 306. Rulebook: SM-CORE-026.

### SM-CORE-027 Submachine State

uml[sm.core.027]
A submachine `State` refers to an entire `StateMachine`. That `StateMachine` is, conceptually, deemed to be nested within the `State`.
Source: OMG UML 2.5.1, 14.2.3.4.1, p. 308. Rulebook: SM-CORE-027.
