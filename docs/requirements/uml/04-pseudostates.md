# Pseudostates and History

This file holds the UML rules about history, initial, choice, junction and terminate `Pseudostate` elements. Each requirement ends with its source in OMG UML 2.5.1.

### SM-PSEUDO-001 Purpose of state history

uml[sm.pseudo.001]
A Region keeps track of the state configuration it was in when it was last exited. A Transition may terminate on a history `Pseudostate` contained in that Region, and the Region is then restored to the recorded configuration the next time the Region becomes active, for example after returning from handling an interrupt. A local Transition inside the Region that returns to its history `Pseudostate` produces the same restoration. The history mechanism removes the need for the modeler to record the configuration explicitly.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309. Rulebook: SM-PSEUDO-001.

### SM-PSEUDO-002 History Pseudostate kinds

uml[sm.pseudo.002]
Two kinds of history `Pseudostate` are provided: `deepHistory` and `shallowHistory`.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309. Rulebook: SM-PSEUDO-002.

### SM-PSEUDO-003 Deep history restores the full configuration

uml[sm.pseudo.003]
A `deepHistory` `Pseudostate` represents the full state configuration of the most recent visit to its containing Region. A Transition terminating on a `deepHistory` `Pseudostate` has the same effect as a Transition that terminated on the innermost State of the preserved state configuration. The entry Behaviors of every State passed on the way are executed.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309. Rulebook: SM-PSEUDO-003.

### SM-PSEUDO-004 Shallow history restores only the topmost substate

uml[sm.pseudo.004]
A `shallowHistory` `Pseudostate` represents a return to only the topmost substate of the most recent state configuration of its containing Region. That substate is entered using the default entry rule, so the substates within it are not restored from history.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309. Rulebook: SM-PSEUDO-004.

### SM-PSEUDO-005 Default history Transition

uml[sm.pseudo.005]
A default history Transition may be defined for a history `Pseudostate`. It originates in the history `Pseudostate` and terminates on a specific Vertex of the Region that contains the history `Pseudostate`. That Vertex is the default history state.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309. Rulebook: SM-PSEUDO-005.

### SM-PSEUDO-006 Conditions for taking the default history Transition

uml[sm.pseudo.006]
The default history Transition is taken only if execution leads to the history `Pseudostate` and the State has never been active before. Otherwise, the appropriate history entry into the Region is executed. The specification also states the condition as applying when the State has no prior history or has reached its `FinalState`. The two statements differ for a State that has reached its `FinalState`, and the specification does not resolve the difference in this section.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309. Rulebook: SM-PSEUDO-006.

### SM-PSEUDO-007 Default entry when no default history Transition exists

uml[sm.pseudo.007]
If no default history Transition is defined and the history `Pseudostate` is entered in a case where the default history Transition would apply, the standard default entry of the Region is performed, as defined by the rules for entering a State.
Source: OMG UML 2.5.1, 14.2.3.4.4, p. 309. Rulebook: SM-PSEUDO-007.

### SM-PSEUDO-010 Initial Pseudostate is the starting point of a Region

uml[sm.pseudo.010]
An `initial` `Pseudostate` represents the starting point of a Region. It is the point from which the behavior contained in the Region commences when the Region is entered via default activation.
Source: OMG UML 2.5.1, 14.2.3.7, p. 312. Rulebook: SM-PSEUDO-010.

### SM-PSEUDO-011 Restrictions on the Transition leaving an initial Pseudostate

uml[sm.pseudo.011]
An `initial` `Pseudostate` is the source of at most one `Transition`. That `Transition` may have an associated effect Behavior. It must not have an associated trigger or guard.
Source: OMG UML 2.5.1, 14.2.3.7, p. 312. Rulebook: SM-PSEUDO-011.

### SM-PSEUDO-012 At most one initial Vertex per Region

uml[sm.pseudo.012]
A Region must not contain more than one `initial` Vertex.
Source: OMG UML 2.5.1, 14.2.3.7, p. 312. Rulebook: SM-PSEUDO-012.

### SM-PSEUDO-013 deepHistory as a variable over the configuration

uml[sm.pseudo.013]
A `deepHistory` `Pseudostate` is a kind of variable that holds the most recent active state configuration of its owning Region. A Transition terminating on it restores the Region to that same state configuration, with all the semantics of entering a State. The entry Behaviors of all States in the restored state configuration are performed in order, starting with the outermost State.
Source: OMG UML 2.5.1, 14.2.3.7, p. 312. Rulebook: SM-PSEUDO-013.

### SM-PSEUDO-014 Placement limits for deepHistory

uml[sm.pseudo.014]
A `deepHistory` `Pseudostate` can be defined only for composite States. At most one `deepHistory` `Pseudostate` may be contained in a Region of a composite State.
Source: OMG UML 2.5.1, 14.2.3.7, p. 312. Rulebook: SM-PSEUDO-014.

### SM-PSEUDO-015 shallowHistory as a variable over the topmost substate

uml[sm.pseudo.015]
A `shallowHistory` `Pseudostate` is a kind of variable that holds the most recent active substate of its containing Region. It does not hold the substates of that substate. A Transition terminating on it restores the Region to that substate, with all the semantics of entering a State.
Source: OMG UML 2.5.1, 14.2.3.7, p. 312. Rulebook: SM-PSEUDO-015.

### SM-PSEUDO-016 Default shallow history state

uml[sm.pseudo.016]
A single outgoing `Transition` may be defined from a `shallowHistory` `Pseudostate`, terminating on a substate of the composite State. That substate is the default shallow history state of the composite State.
Source: OMG UML 2.5.1, 14.2.3.7, p. 312-313. Rulebook: SM-PSEUDO-016.

### SM-PSEUDO-017 Placement limits for shallowHistory

uml[sm.pseudo.017]
A `shallowHistory` `Pseudostate` can be defined only for composite States. At most one `shallowHistory` `Pseudostate` may be included in a Region of a composite State.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313. Rulebook: SM-PSEUDO-017.

### SM-PSEUDO-022 junction merges or splits compound paths

uml[sm.pseudo.022]
A `junction` `Pseudostate` connects multiple `Transition`s into compound paths between States. It may merge several incoming `Transition`s into a single outgoing `Transition` that represents a shared continuation path. It may also split an incoming `Transition` into several outgoing `Transition` segments that carry different guard Constraints.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313. Rulebook: SM-PSEUDO-022.

### SM-PSEUDO-023 junction guards are evaluated statically

uml[sm.pseudo.023]
The guard Constraints of the outgoing `Transition`s of a `junction` are evaluated before any compound transition containing that `junction` is executed. The `junction` is therefore a static conditional branch.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313. Rulebook: SM-PSEUDO-023.

### SM-PSEUDO-024 Compound transition disabled when no valid configuration is reachable

uml[sm.pseudo.024]
For a particular compound transition, the combination of Transition paths and guard values may prevent the compound transition from reaching a valid state configuration. In that case the entire compound transition is disabled, even though its Triggers are enabled.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313. Rulebook: SM-PSEUDO-024.

### SM-PSEUDO-027 choice evaluates guards dynamically

uml[sm.pseudo.027]
A `choice` `Pseudostate` serves the same purposes as a `junction`, but the guard Constraints on all of its outgoing `Transition`s are evaluated dynamically, when the traversal of the compound transition reaches the `choice`. A `choice` therefore realizes a dynamic conditional branch. The decision may depend on the results of Behavior executions performed in the same compound transition before the `choice` is reached.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313. Rulebook: SM-PSEUDO-027.

### SM-PSEUDO-029 A choice with no true guard is ill formed

uml[sm.pseudo.029]
If none of the guards on the outgoing `Transition`s of a `choice` evaluates to true, the model is considered ill formed. The specification recommends that every `choice` `Pseudostate` have one outgoing `Transition` with the predefined "else" guard to avoid this.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313. Rulebook: SM-PSEUDO-029.

### SM-PSEUDO-030 Entering terminate ends the StateMachine immediately

uml[sm.pseudo.030]
Entering a `terminate` `Pseudostate` terminates the execution of the `StateMachine` immediately. The `StateMachine` does not exit any States and does not perform any exit Behaviors.
Source: OMG UML 2.5.1, 14.2.3.7, p. 313. Rulebook: SM-PSEUDO-030.

### SM-PSEUDO-032 History Pseudostate applies to the directly enclosing Region

uml[sm.pseudo.032]
A `shallowHistory` or `deepHistory` `Pseudostate` applies to the State Region that directly encloses it.
Source: OMG UML 2.5.1, 14.2.4.6, p. 327. Rulebook: SM-PSEUDO-032.
